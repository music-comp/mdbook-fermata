use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    env, fs, io,
    path::{Component, Path},
    process::Command,
};
use verovioxide::{FooterMode, HeaderMode, Options, Png, Toolkit};

mod markdown;
mod midi;
mod score;

use markdown::replace;

#[cfg(test)]
mod fidelity_tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Renderer {
    Html,
    Epub,
}

impl Renderer {
    fn parse(name: &str) -> Result<Self> {
        match name {
            "html" => Ok(Self::Html),
            "epub" => Ok(Self::Epub),
            _ => anyhow::bail!("unsupported renderer {name}"),
        }
    }
}

fn validate_chapter_path(path: &Path) -> Result<()> {
    ensure!(
        !path.as_os_str().is_empty()
            && path.components().all(|c| matches!(c, Component::Normal(_))),
        "unsafe chapter path {}",
        path.display()
    );
    Ok(())
}

fn source_root(book_root: &Path, src: &Path) -> Result<std::path::PathBuf> {
    ensure!(
        src.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        "unsafe book source path {}",
        src.display()
    );
    let root = book_root.canonicalize().context("resolving book root")?;
    let source = root
        .join(src)
        .canonicalize()
        .context("resolving book source")?;
    ensure!(
        source.starts_with(&root),
        "book source escapes the book root"
    );
    Ok(source)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [verb, renderer] if verb == "supports" => {
            std::process::exit(if Renderer::parse(renderer).is_ok() {
                0
            } else {
                1
            });
        }
        [flag] if matches!(flag.as_str(), "-h" | "--help") => {
            println!(
                "mdbook-fermata [--help | --version]\n       mdbook-fermata supports <renderer>\n\nWithout arguments, read mdBook preprocessor JSON from stdin."
            );
            return Ok(());
        }
        [flag] if matches!(flag.as_str(), "-V" | "--version") => {
            println!("mdbook-fermata {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [] => {}
        _ => anyhow::bail!("expected mdBook input, supports <renderer>, --help or --version"),
    }
    let (ctx, mut book) = mdbook_preprocessor::parse_input(io::stdin())?;
    let renderer = Renderer::parse(&ctx.renderer)?;
    let root = source_root(&ctx.root, &ctx.config.book.src)?;
    // Validate the entire input before any rendering or media writes.
    for chapter in book.chapters() {
        let Some(path) = &chapter.path else { continue };
        validate_chapter_path(path)?;
        replace(&chapter.content, path, |source, _| {
            score::compile(source)?;
            Ok(String::new())
        })?;
    }
    let mut result = Ok(());
    book.for_each_chapter_mut(|chapter| {
        if result.is_err() {
            return;
        }
        if let Some(path) = &chapter.path {
            let mut number = 0;
            result = replace(&chapter.content, path, |source, alt| {
                number += 1;
                engrave(source, alt, &root, path, renderer, number)
            })
            .map(|content| chapter.content = content);
        }
    });
    result?;
    serde_json::to_writer(io::stdout().lock(), &book)?;
    Ok(())
}

fn save(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
    let dest = dir.join(name);
    if fs::read(&dest).ok().as_deref() != Some(data) {
        let tmp = tempfile::NamedTempFile::new_in(dir)?;
        fs::write(tmp.path(), data)?;
        tmp.persist(dest)?;
    }
    Ok(())
}

fn engrave(
    score: &str,
    alt: &str,
    root: &Path,
    path: &Path,
    renderer: Renderer,
    number: usize,
) -> Result<String> {
    let ir = score::compile(score)?;
    let xml = fermata::musicxml::emit(&ir)?;
    let mut tk = Toolkit::new()?;
    tk.set_options(
        &Options::builder()
            .page_width(1200)
            .adjust_page_height(true)
            .header(HeaderMode::None)
            .footer(FooterMode::None)
            .build(),
    )?;
    tk.load_data(&xml)?;
    ensure!(tk.page_count() > 0, "no pages in score");
    let id = format!("{:x}", Sha256::digest(score.as_bytes()));
    let folder = format!("fermata-media/{}", &id[..20]);
    let dir = root.join(&folder);
    fs::create_dir_all(&dir)?;
    let html = renderer == Renderer::Html;
    let depth = path.components().count().saturating_sub(1);
    let prefix = "../".repeat(depth);
    let url = format!("{prefix}{folder}");
    let alt = if alt.is_empty() { "Music example" } else { alt };
    let label = markdown::markdown_text(alt);
    let mut md = String::new();
    for page in 1..=tk.page_count() {
        let png: Vec<u8> = tk.render(Png::page(page).width(1400).white_background())?;
        let name = format!("page-{page}.png");
        save(&dir, &name, &png)?;
        md.push_str(&format!("![{label}, page {page}]({url}/{name})\n\n"));
    }
    if html {
        save(&dir, "score.musicxml", xml.as_bytes())?;
        let bytes = midi::render(&tk, &ir)?;
        midly::Smf::parse(&bytes).context("invalid MIDI export")?;
        save(&dir, "score.mid", &bytes)?;
        if let Some(sf) = env::var_os("FERMATA_SOUNDFONT") {
            let scratch = tempfile::tempdir()?;
            let midi = scratch.path().join("score.mid");
            fs::write(&midi, &bytes)?;
            let wav = scratch.path().join("preview.wav");
            let result = Command::new("fluidsynth")
                .args(["-ni", "-q", "-F"])
                .arg(&wav)
                .args(["-r", "44100"])
                .arg(sf)
                .arg(&midi)
                .output()
                .context("starting FluidSynth")?;
            ensure!(
                result.status.success(),
                "FluidSynth failed {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let audio = fs::read(&wav)?;
            ensure!(
                audio.starts_with(b"RIFF") && audio.len() > 44,
                "invalid WAV preview"
            );
            save(&dir, "preview.wav", &audio)?;
            let audio_label = markdown::html_attribute(&format!("Example {number}: {alt}"));
            md.push_str(&format!(
                "<audio controls preload=\"none\" aria-label=\"{audio_label}\" src=\"{url}/preview.wav\"></audio>\n\n"
            ));
        }
        let description = markdown::markdown_text(&format!("Example {number}: {alt}"));
        md.push_str(&format!(
            "[{description} — MusicXML]({url}/score.musicxml) · [{description} — MIDI]({url}/score.mid)\n\n"
        ));
    }
    Ok(md)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiple_fences() -> Result<()> {
        let input = "# D⟨4⟩\n\n~~~fermata D in fourths\nabc\n~~~\n\n~~~rust\nx\n~~~\n\n~~~fermata\ndef\n~~~\n";
        let output = replace(input, Path::new("x.md"), |code, alt| {
            Ok(format!("({alt}) {}", code.trim()))
        })?;
        assert_eq!(
            output,
            "# D⟨4⟩\n\n(D in fourths) abc\n\n~~~rust\nx\n~~~\n\n() def\n"
        );
        Ok(())
    }
    #[test]
    fn error_location() {
        let err = replace(
            "hi\n\n~~~fermata\n(bad\n~~~",
            Path::new("intro.md"),
            |s, _| {
                fermata::parse(s)?;
                Ok(String::new())
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("intro.md:3"));
    }
}

#[test]
fn fourths_in_time_and_together() -> Result<()> {
    use midly::{MidiMessage, TrackEventKind};
    let dir = tempfile::tempdir()?;
    let path = Path::new("lesson/index.md");
    let lesson = include_str!("../examples/engraving/src/lesson/README.md");
    let html = replace(lesson, path, |s, a| {
        engrave(s, a, dir.path(), path, Renderer::Html, 1)
    })?;
    let epub = replace(lesson, path, |s, a| {
        engrave(s, a, dir.path(), path, Renderer::Epub, 1)
    })?;
    assert!(
        html.contains("../fermata-media/")
            && html.contains("score.musicxml")
            && html.contains("score.mid")
    );
    assert!(
        epub.contains("../fermata-media/")
            && !epub.contains("score.mid")
            && !epub.contains("<audio")
    );
    let media = fs::read_dir(dir.path().join("fermata-media"))?
        .next()
        .unwrap()?
        .path();
    assert!(fs::read(media.join("page-1.png"))?.starts_with(b"\x89PNG"));
    let xml = fs::read_to_string(media.join("score.musicxml"))?;
    assert!(!xml.contains("<key>"), "the example has no declared key");
    assert!(xml.contains("<score-partwise") && xml.matches("<note").count() == 8);
    let bytes = fs::read(media.join("score.mid"))?;
    let midi = midly::Smf::parse(&bytes)?;
    let midly::Timing::Metrical(ticks) = midi.header.timing else {
        anyhow::bail!("expected metrical time")
    };
    let beat = u32::from(ticks.as_int());
    let mut notes = Vec::new();
    for track in midi.tracks {
        let mut time = 0;
        for event in track {
            time += event.delta.as_int();
            if let TrackEventKind::Midi {
                message: MidiMessage::NoteOn { key, vel },
                ..
            } = event.kind
                && vel.as_int() != 0
            {
                notes.push((time, key.as_int()));
            }
        }
    }
    assert_eq!(
        notes,
        [
            (0, 62),
            (beat, 67),
            (2 * beat, 72),
            (3 * beat, 77),
            (4 * beat, 62),
            (4 * beat, 67),
            (4 * beat, 72),
            (4 * beat, 77)
        ]
    );
    Ok(())
}

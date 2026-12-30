use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Component, Path, PathBuf},
};
use verovioxide::{FooterMode, HeaderMode, Options, Png, Toolkit};

mod audio;
mod markdown;
mod media;
mod midi;
mod score;

use markdown::{FenceOptions, replace};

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
        !src.as_os_str().is_empty() && src.components().all(|c| matches!(c, Component::Normal(_))),
        "book source must be a named relative child: {}",
        src.display()
    );
    let root = book_root.canonicalize().context("resolving book root")?;
    let mut source = root.clone();
    for component in src.components() {
        let Component::Normal(name) = component else {
            anyhow::bail!("unsafe source path")
        };
        ensure!(
            !name
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(".mdbook-fermata"),
            "reserved source path"
        );
        source.push(name);
        let metadata = fs::symlink_metadata(&source).context("inspecting book source")?;
        ensure!(
            !metadata.file_type().is_symlink() && metadata.is_dir(),
            "symlink or non-directory in book source"
        );
    }
    ensure!(
        source.starts_with(&root) && source != root,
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
    let outputs = ctx.config.outputs::<serde_json::Value>()?;
    let html = outputs.is_empty() || ctx.config.contains_key("output.html");
    let soundfont = html
        .then(|| env::var_os("FERMATA_SOUNDFONT"))
        .flatten()
        .map(PathBuf::from);
    let mut generation = Generation::new(html, soundfont);
    let mut result = Ok(());
    book.for_each_chapter_mut(|chapter| {
        if result.is_err() {
            return;
        }
        if let Some(path) = &chapter.path {
            let mut number = 0;
            result = replace(&chapter.content, path, |source, options| {
                number += 1;
                generation.render(source, options, path, renderer, number)
            })
            .map(|content| chapter.content = content);
        }
    });
    result?;
    media::publish(&ctx.root.canonicalize()?, &root, &generation.files)?;
    serde_json::to_writer(io::stdout().lock(), &book)?;
    Ok(())
}

struct Generation {
    files: media::Files,
    // XML digest to the number of rendered pages, scoped to this invocation.
    pages: BTreeMap<String, u32>,
    html: bool,
    soundfont: Option<PathBuf>,
}

impl Generation {
    fn new(html: bool, soundfont: Option<PathBuf>) -> Self {
        Self {
            files: BTreeMap::new(),
            pages: BTreeMap::new(),
            html,
            soundfont,
        }
    }

    fn render(
        &mut self,
        score: &str,
        options: &FenceOptions,
        path: &Path,
        renderer: Renderer,
        number: usize,
    ) -> Result<String> {
        let ir = score::compile(score)?;
        let xml = fermata::musicxml::emit(&ir)?;
        let digest = format!("{:x}", Sha256::digest(xml.as_bytes()));
        let id = &digest[..20];
        let folder = format!("fermata-media/{id}");
        let count = if let Some(count) = self.pages.get(&digest) {
            *count
        } else {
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
            let count = tk.page_count();
            ensure!(count > 0, "no pages in score");
            for page in 1..=count {
                let png: Vec<u8> = tk.render(Png::page(page).width(1400).white_background())?;
                let name = PathBuf::from(id).join(format!("page-{page}.png"));
                ensure!(
                    self.files.insert(name, png).is_none(),
                    "score media identity collision"
                );
            }
            if self.html {
                self.files
                    .insert(PathBuf::from(id).join("score.musicxml"), xml.into_bytes());
                let bytes = midi::render(&tk, &ir)?;
                midly::Smf::parse(&bytes).context("invalid MIDI export")?;
                if let Some(font) = &self.soundfont {
                    let wav = audio::synthesize(&bytes, font)?;
                    self.files
                        .insert(PathBuf::from(id).join("preview.wav"), wav);
                }
                self.files
                    .insert(PathBuf::from(id).join("score.mid"), bytes);
            }
            self.pages.insert(digest, count);
            count
        };
        let depth = path.components().count().saturating_sub(1);
        let url = format!("{}{folder}", "../".repeat(depth));
        let alt = options.alt_text.as_deref().unwrap_or("Music example");
        let label = markdown::markdown_text(alt);
        let mut md = String::new();
        for page in 1..=count {
            md.push_str(&format!(
                "![{label}, page {page}]({url}/page-{page}.png)\n\n"
            ));
        }
        if let Some(caption) = &options.caption {
            md.push_str(&format!(
                "*{}*\n\n",
                markdown::markdown_text(caption.trim())
            ));
        }
        if renderer == Renderer::Html {
            if self.soundfont.is_some() {
                let audio_label = markdown::html_attribute(&format!("Example {number}: {alt}"));
                md.push_str(&format!("<audio controls preload=\"none\" aria-label=\"{audio_label}\" src=\"{url}/preview.wav\"></audio>\n\n"));
            }
            md.push_str(&format!("[Example {number}: MusicXML]({url}/score.musicxml) · [Example {number}: MIDI]({url}/score.mid)\n\n"));
        }
        Ok(md)
    }
}

// Test helper writes one generation into an isolated temporary directory.
#[cfg(test)]
fn engrave(
    score: &str,
    options: &FenceOptions,
    root: &Path,
    path: &Path,
    renderer: Renderer,
    number: usize,
) -> Result<String> {
    let html = renderer == Renderer::Html;
    let font = html
        .then(|| env::var_os("FERMATA_SOUNDFONT"))
        .flatten()
        .map(PathBuf::from);
    let mut generation = Generation::new(html, font);
    let markdown = generation.render(score, options, path, renderer, number)?;
    for (name, data) in generation.files {
        let dest = root.join("fermata-media").join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, data)?;
    }
    Ok(markdown)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiple_fences() -> Result<()> {
        let input = "# D⟨4⟩\n\n~~~fermata,alt-text:\"D in fourths\"\nabc\n~~~\n\n~~~rust\nx\n~~~\n\n~~~fermata\ndef\n~~~\n";
        let output = replace(input, Path::new("x.md"), |code, options| {
            let alt = options.alt_text.as_deref().unwrap_or_default();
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
    let (_, example) = include_str!("../README.md")
        .split_once("~~~~markdown\n")
        .context("missing README example")?;
    let (fence, _) = example
        .split_once("\n~~~~")
        .context("missing end of README example")?;
    assert!(
        lesson.contains(fence),
        "README and example book must use the same fence"
    );
    let html = replace(lesson, path, |s, a| {
        engrave(s, a, dir.path(), path, Renderer::Html, 1)
    })?;
    let epub = replace(lesson, path, |s, a| {
        engrave(s, a, dir.path(), path, Renderer::Epub, 1)
    })?;
    for output in [&html, &epub] {
        assert!(output.contains(r"*Three fourths stacked above D\.*"));
        assert!(
            output.contains(r"![D4\, G4\, C5 and F5 in ascending fourths\, then together, page 1]")
        );
    }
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

use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use pulldown_cmark::{Event, Parser, Tag};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

const SCORE: &str = "(score (part :piano (measure (note d4 :q))))";

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-fermata"))
        .args(args)
        .env_remove("FERMATA_SOUNDFONT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(mut stdin) = child.stdin.take() {
        // Introspection can exit before reading stdin.
        let _ = stdin.write_all(input);
    }
    child.wait_with_output().unwrap()
}

fn input(root: &Path, renderer: &str, chapters: Vec<Chapter>) -> Vec<u8> {
    let ctx = PreprocessorContext::new(root.to_owned(), Config::default(), renderer.to_owned());
    let book = Book::new_with_items(chapters.into_iter().map(Into::into).collect());
    serde_json::to_vec(&(ctx, book)).unwrap()
}

fn chapter(path: &str, content: &str) -> Chapter {
    Chapter::new(path, content.to_owned(), path, vec![])
}

fn fence(score: &str) -> String {
    format!("~~~fermata,alt-text:\"Example\"\n{score}\n~~~\n")
}

fn assert_failure(output: &Output, diagnostic: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(diagnostic), "{stderr}");
}

#[test]
fn test_protocol_supports_and_introspection() {
    for renderer in ["html", "epub", "pdf"] {
        let output = run(&["supports", renderer], b"invalid input");
        assert_eq!(output.status.success(), renderer != "pdf");
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
    for flag in ["-h", "--help", "-V", "--version"] {
        let output = run(&[flag], b"invalid input");
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("mdbook-fermata"));
        assert!(output.stderr.is_empty());
    }
    assert_failure(&run(&["unexpected"], b""), "expected mdBook input");
    assert_failure(&run(&[], b"{"), "Unable to parse the input");
}

#[test]
fn test_protocol_rejects_unsupported_renderer_and_unsafe_paths_without_writes() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    for (renderer, path, error) in [
        ("pdf", "index.md", "unsupported renderer"),
        ("html", "../escape.md", "unsafe chapter path"),
        ("html", "/escape.md", "unsafe chapter path"),
    ] {
        let data = input(
            root.path(),
            renderer,
            vec![
                chapter("first.md", &fence(SCORE)),
                chapter(path, &fence(SCORE)),
            ],
        );
        assert_failure(&run(&[], &data), error);
        assert!(!root.path().join("src/fermata-media").exists());
    }
}

#[cfg(unix)]
#[test]
fn test_protocol_rejects_source_symlink_escape() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    symlink(outside.path(), root.path().join("src")).unwrap();
    let data = input(
        root.path(),
        "html",
        vec![chapter("index.md", &fence(SCORE))],
    );
    assert_failure(&run(&[], &data), "symlink");
    assert!(!outside.path().join("fermata-media").exists());
}

#[test]
fn test_protocol_draft_and_unrelated_markdown_are_unchanged() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let prose = "α ♫\n\n> ~~~rust\n> x\n> ~~~\n\n- item\n\n  ~~~text\n  y\n  ~~~\n";
    let mut draft = Chapter::new_draft("Draft", vec![]);
    draft.content = fence("(score (bad-part))");
    let data = input(root.path(), "html", vec![chapter("index.md", prose), draft]);
    let output = run(&[], &data);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let book: Book = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(book.items[0], chapter("index.md", prose).into());
    assert!(
        book.items[1]
            == Chapter {
                content: fence("(score (bad-part))"),
                ..Chapter::new_draft("Draft", vec![])
            }
            .into()
    );
    assert!(!root.path().join("src/fermata-media").exists());
}

#[test]
fn test_protocol_rejects_nested_unclosed_and_skipped_forms_before_writes() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    for (bad, expected) in [
        (
            format!("α\n\n> ~~~fermata\n> {SCORE}\n> ~~~\n"),
            "standalone fence",
        ),
        (
            format!("α\n\n- item\n\n  ~~~fermata\n  {SCORE}\n  ~~~\n"),
            "standalone fence",
        ),
        (format!("α\n\n~~~fermata\n{SCORE}\n"), "unclosed fence"),
        (
            fence("(score (bad-part :piano (measure (note c4 :q))))"),
            "at least one part",
        ),
        (
            fence("(score (part :piano (measure (note c4 :q))) (bad-part :violin))"),
            "unrecognized score form",
        ),
        (
            fence("(score (part :piano (bad-measure (note c4 :q))))"),
            "unrecognized part form",
        ),
        (
            fence("(score (part :piano (measure (note c4 :q) (bad-note d4 :q))))"),
            "unrecognized measure form",
        ),
        (
            fence("(score (part :piano (measure :time (4 4) (note c4 :q))))"),
            "unrecognized measure form",
        ),
    ] {
        let data = input(
            root.path(),
            "html",
            vec![
                chapter("first.md", &fence(SCORE)),
                chapter("nested/bad.md", &bad),
            ],
        );
        let output = run(&[], &data);
        assert_failure(&output, expected);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("nested/bad.md:"), "{stderr}");
        assert!(!root.path().join("src/fermata-media").exists());
    }
}

#[test]
fn test_protocol_rest_tuplet_and_long_closing_fence() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let content = "♫ before\n\n````fermata,alt-text:\"Rest\"\n(score (part :piano (measure (rest :w))))\n`````\n\n~~~fermata,alt-text:\"Triplet\"\n(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8)))))\n~~~\n\n♫ after\n";
    let output = run(
        &[],
        &input(
            root.path(),
            "html",
            vec![chapter("nested/index.md", content)],
        ),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let book: Book = serde_json::from_slice(&output.stdout).unwrap();
    let result = &book.chapters().next().unwrap().content;
    assert!(result.starts_with("♫ before\n\n") && result.ends_with("\n♫ after\n"));
    assert!(result.contains("../fermata-media/"));
}

#[test]
fn test_protocol_labels_escape_markdown_and_distinguish_occurrences() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let content = format!(
        "~~~fermata,caption:\"A, [link](url) *music* <tag>\",alt-text:\"A [B] <tag> & \\\"quote\\\" ♫\"\n{SCORE}\n~~~\n\n~~~fermata,alt-text:\"Second ♭\",caption:\"Another example\"\n{SCORE}\n~~~\n"
    );
    let output = run(
        &[],
        &input(root.path(), "html", vec![chapter("index.md", &content)]),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let book: Book = serde_json::from_slice(&output.stdout).unwrap();
    let markdown = &book.chapters().next().unwrap().content;
    let mut links = 0;
    let mut images = 0;
    let mut text = String::new();
    for event in Parser::new(markdown) {
        match event {
            Event::Start(Tag::Link { .. }) => links += 1,
            Event::Start(Tag::Image { .. }) => images += 1,
            Event::Text(value) => text.push_str(&value),
            Event::InlineHtml(_) | Event::Html(_) => panic!("description became HTML"),
            _ => {}
        }
    }
    assert_eq!((links, images), (4, 2));
    assert!(text.contains("A, [link](url) *music* <tag>"), "{text}");
    assert!(text.contains("Another example"), "{text}");
    assert!(text.contains("Second ♭, page 1"), "{text}");
    assert!(text.contains("A [B] <tag> & \"quote\" ♫"), "{text}");
    assert!(
        text.contains("Example 1:") && text.contains("Example 2:"),
        "{text}"
    );
}

fn configured_input(
    root: &Path,
    renderer: &str,
    outputs: serde_json::Value,
    chapters: Vec<Chapter>,
) -> Vec<u8> {
    let mut data: serde_json::Value =
        serde_json::from_slice(&input(root, renderer, chapters)).unwrap();
    data[0]["config"]["output"] = outputs;
    serde_json::to_vec(&data).unwrap()
}

fn tree(root: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    fn walk(
        root: &Path,
        dir: &Path,
        out: &mut std::collections::BTreeMap<std::path::PathBuf, Vec<u8>>,
    ) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    if root.exists() {
        walk(root, root, &mut out);
    }
    out
}

#[test]
fn test_lifecycle_unchanged_retry_removal_and_lock_contention() {
    use fd_lock::RwLock;
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let media = root.path().join("src/fermata-media");
    let data = input(
        root.path(),
        "html",
        vec![chapter("index.md", &fence(SCORE))],
    );
    let output = run(&[], &data);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let before = tree(&media);
    assert_eq!(before.len(), 4); // marker, PNG, XML and MIDI
    let marker = media.join(".mdbook-fermata.md");
    let modified = fs::metadata(&marker).unwrap().modified().unwrap();
    let again = run(&[], &data);
    assert!(again.status.success());
    assert_eq!(tree(&media), before);
    assert_eq!(fs::metadata(&marker).unwrap().modified().unwrap(), modified);
    let bad = input(
        root.path(),
        "html",
        vec![
            chapter("index.md", &fence(SCORE)),
            chapter(
                "late.md",
                &fence("(score (part :piano (measure (bad-note))))"),
            ),
        ],
    );
    assert_failure(&run(&[], &bad), "late.md:");
    assert_eq!(tree(&media), before);
    let lock_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.path().join(".mdbook-fermata.lock"))
        .unwrap();
    let mut lock = RwLock::new(lock_file);
    let guard = lock.write().unwrap();
    assert_failure(&run(&[], &data), "locked by another build");
    drop(guard);
    assert!(run(&[], &data).status.success());
    let sentinel = media.join("unowned.txt");
    fs::write(&sentinel, b"keep").unwrap();
    let empty = input(
        root.path(),
        "html",
        vec![chapter("index.md", "No scores.\n")],
    );
    assert!(run(&[], &empty).status.success());
    assert_eq!(fs::read(sentinel).unwrap(), b"keep");
    assert_eq!(tree(&media).len(), 2); // marker and unowned sentinel
    assert!(run(&[], &data).status.success());
}

#[cfg(unix)]
#[test]
fn test_lifecycle_audio_renderer_union_and_fresh_failures() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let bin = root.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let tool = bin.join("fluidsynth");
    let font = root.path().join("bank.sf2");
    let wave = root.path().join("wave.wav");
    fs::write(&font, b"RIFF\x04\0\0\0sfbk").unwrap();
    let mut wav = b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0".to_vec();
    wav.extend(b"\x01\0\x02\0\x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0data\x04\0\0\0\0\0\0\0");
    fs::write(&wave, &wav).unwrap();
    fs::write(&tool, b"#!/bin/sh\n/bin/cp \"$TEST_WAVE\" \"$4\"\n").unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let run_audio = |data: &[u8], font: &Path| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-fermata"))
            .env("PATH", &bin)
            .env("TEST_WAVE", &wave)
            .env("FERMATA_SOUNDFONT", font)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(data).unwrap();
        child.wait_with_output().unwrap()
    };
    let media = root.path().join("src/fermata-media");
    let outputs = serde_json::json!({"html": {}, "epub": {}});
    let content = format!(
        "~~~fermata,caption:\"Listen\",alt-text:\"A <>& \\\"quoted\\\" 'x'\"\n{SCORE}\n~~~\n\n~~~fermata,alt-text:\"Second\"\n{SCORE}\n~~~\n"
    );
    let html = configured_input(
        root.path(),
        "html",
        outputs.clone(),
        vec![chapter("index.md", &content)],
    );
    let epub = configured_input(
        root.path(),
        "epub",
        outputs,
        vec![chapter("index.md", &content)],
    );
    for data in [&epub, &html, &html, &epub] {
        let output = run_audio(data, &font);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let book: Book = serde_json::from_slice(&output.stdout).unwrap();
        let markdown = &book.chapters().next().unwrap().content;
        assert!(markdown.contains("Example 1:") || !markdown.contains("score.mid"));
        if markdown.contains("<audio") {
            assert!(markdown.contains("A &lt;&gt;&amp; &quot;quoted&quot; &#39;x&#39;"));
            assert!(markdown.contains("Example 2: MIDI"));
        }
        assert_eq!(tree(&media).len(), 5);
    }
    let before = tree(&media);
    fs::write(
        &tool,
        b"#!/bin/sh\necho 'fluidsynth: error: failed' >&2\nexit 0\n",
    )
    .unwrap();
    assert_failure(&run_audio(&html, &font), "FluidSynth failed");
    assert_eq!(tree(&media), before);
    fs::write(&tool, b"#!/bin/sh\nexit 9\n").unwrap();
    assert_failure(&run_audio(&html, &font), "FluidSynth failed");
    assert_eq!(tree(&media), before);
    assert_failure(
        &run_audio(&html, &root.path().join("missing.sf2")),
        "SoundFont",
    );
    assert_eq!(tree(&media), before);
    let off = run(&[], &html);
    assert!(
        off.status.success(),
        "{}",
        String::from_utf8_lossy(&off.stderr)
    );
    assert_eq!(tree(&media).len(), 4);
    assert!(!tree(&media).keys().any(|p| p.ends_with("preview.wav")));
    let only_epub = configured_input(
        root.path(),
        "epub",
        serde_json::json!({"epub": {}}),
        vec![chapter("index.md", &content)],
    );
    let output = run_audio(&only_epub, &root.path().join("missing.sf2"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(tree(&media).len(), 2); // marker and PNG
    assert!(!String::from_utf8_lossy(&output.stdout).contains("score.mid"));
}

#[test]
fn test_lifecycle_multipage_shrink_preserves_nested_sentinel() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    let long = format!(
        "(score (part :piano {}))",
        "(measure (note c4 :w)) ".repeat(96)
    );
    let media = root.path().join("src/fermata-media");
    let output = run(
        &[],
        &input(
            root.path(),
            "html",
            vec![chapter(
                "index.md",
                &format!("~~~fermata,caption:\"Long score\"\n{long}\n~~~\n"),
            )],
        ),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let old = tree(&media);
    let pages = old
        .keys()
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .count();
    assert!(pages > 1, "expected multiple pages, got {pages}");
    let book: Book = serde_json::from_slice(&output.stdout).unwrap();
    let content = &book.chapters().next().unwrap().content;
    assert_eq!(content.matches("*Long score*").count(), 1);
    let (music, downloads) = content.split_once("*Long score*").unwrap();
    assert!(music.contains(&format!("Music example, page {pages}")));
    assert!(downloads.contains("Example 1: MusicXML"));
    let folder = fs::read_dir(&media)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.is_dir())
        .unwrap();
    fs::write(folder.join("sentinel.txt"), b"keep").unwrap();
    let short = run(
        &[],
        &input(
            root.path(),
            "html",
            vec![chapter("index.md", &fence(SCORE))],
        ),
    );
    assert!(
        short.status.success(),
        "{}",
        String::from_utf8_lossy(&short.stderr)
    );
    assert_eq!(fs::read(folder.join("sentinel.txt")).unwrap(), b"keep");
    assert!(!folder.join("page-1.png").exists());
    assert_eq!(tree(&media).len(), 5);
}

#[test]
fn test_protocol_bad_fence_options_report_location_before_writes() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    for (suffix, expected) in [
        (" Old description", "alt-text"),
        (r#",caption:"abc",caption:"def""#, "duplicate"),
        (r#",alt-text:"abc",alt-text:"def""#, "duplicate"),
        (r#",title:"abc""#, "unknown"),
        (r#",caption:"abc" extra"#, "comma"),
        (r#",caption:"abc","#, "expected"),
        (r#",caption:"unterminated"#, "quoted"),
        (",alt-text:123", "quoted"),
        (r#",alt-text:" ""#, "empty"),
        (r#",caption:"one\ntwo""#, "control"),
    ] {
        let bad = format!("♬\n\n~~~fermata{suffix}\n{SCORE}\n~~~\n");
        let data = input(
            root.path(),
            "html",
            vec![
                chapter("first.md", &fence(SCORE)),
                chapter("lesson/bad.md", &bad),
            ],
        );
        let output = run(&[], &data);
        assert_failure(&output, "lesson/bad.md:3");
        assert_failure(&output, expected);
        assert!(!root.path().join("src/fermata-media").exists());
    }
}

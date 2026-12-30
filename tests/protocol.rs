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
    format!("~~~fermata Example\n{score}\n~~~\n")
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
    assert_failure(&run(&[], &data), "escapes the book root");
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
    let content = "♫ before\n\n````fermata Rest\n(score (part :piano (measure (rest :w))))\n`````\n\n~~~fermata Triplet\n(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8)))))\n~~~\n\n♫ after\n";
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
        "~~~fermata A [B] <tag> & \"quote\" ♫\n{SCORE}\n~~~\n\n~~~fermata Second ♭\n{SCORE}\n~~~\n"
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
    assert!(text.contains("A [B] <tag> & \"quote\" ♫"), "{text}");
    assert!(
        text.contains("Example 1:") && text.contains("Example 2:"),
        "{text}"
    );
}

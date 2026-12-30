# mdbook-fermata

Write a score once in a Markdown fence. HTML readers get the engraved pages, MusicXML and MIDI downloads, and an optional audio player. EPUB readers get the same page images and descriptions. Both formats work without client-side engraving or a network connection.

## Try the two-bar example

Try playing D4, G4, C5 and F5 one after the other. Then sound them together. Which note do you find yourself singing over the chord?

~~~~markdown
```fermata,caption:"Three fourths stacked above D.",alt-text:"D4, G4, C5 and F5 in ascending fourths, then together"
(score (part :piano
  (measure (time 4 4) (clef :treble)
    (note D4 :q) (note G4 :q) (note C5 :q) (note F5 :q))
  (measure (chord (D4 G4 C5 F5) :w))))
```
~~~~

![mdBook chapter showing D4, G4, C5 and F5 in ascending fourths and then as a chord, with the caption “Three fourths stacked above D.”, an audio player and MusicXML and MIDI links.](docs/images/four-notes-three-fourths.png)

The `caption` appears below the score. The `alt-text` describes the notes for readers using a screen reader and labels the audio player.

The score leaves its key open. Fermata 0.3.1 compiles it with `KeyPolicy::ExplicitOnly`, so neither download invents C major. To declare C major explicitly, add `(key c :major)` before the first note.

## Install the preprocessor

Building the plugin requires Rust 1.88 or newer and a C/C++ toolchain. On macOS install the Xcode Command Line Tools and run `export MACOSX_DEPLOYMENT_TARGET=13.3` in the build shell (or choose a newer deployment target). The first build compiles the native source bundled with Verovioxide 0.4.0. Cargo fetches all dependencies from crates.io.

Use a current stable Rust toolchain for the full setup. mdBook 0.5.4 supports Rust 1.88. Building the separate mdbook-epub 0.5.4 renderer requires Rust 1.96 or newer. For HTML alone, skip the second command.

```sh
cargo install --locked --version '=0.5.4' mdbook
cargo install --locked --version '=0.5.4' mdbook-epub
cargo install --locked --version '=0.1.0' mdbook-fermata
```

To install the plugin from a checkout or unpacked crate, use `cargo install --locked --path .` for the last command. Make sure the installed binaries are on `PATH`.

Add these sections to your book's `book.toml`. If an output section already exists, keep its settings and only add the missing sections.

```toml
[preprocessor.fermata]
command = "mdbook-fermata"

[output.html]

[output.epub]
epub-version = 3
```

Put the score fence in a chapter listed in `src/SUMMARY.md`. Run `mdbook build` from the book root. With both renderers enabled, open `book/html/index.html` or the EPUB in `book/epub/`. For HTML alone, omit both output sections to use mdBook's default renderer.

## Build the included example

Run these commands from the checkout or unpacked source package. The sample book uses Cargo to run the local plugin. It needs mdBook and mdbook-epub on `PATH` and one of Helvetica, Arial, Liberation Sans or DejaVu Sans installed.

```sh
cargo run --locked --example partials
mdbook build examples/engraving
```

Open `examples/engraving/book/html/index.html` or the EPUB in `examples/engraving/book/epub/`. The “Four notes, three fourths” chapter shows the example above.

## Scores, captions and alt text

Use a standalone fence with a complete score. Leave the fence out of lists and blockquotes. Backticks and tildes both work. The plugin numbers downloads within each chapter.

Start with `fermata` and add either or both options in any order. A bare `fermata` fence also works. Put a comma before each option and enclose its value in double quotes. Commas inside quotes are part of the text. Write `\"` for a literal double quote and `\\` for a backslash.

- `caption` prints plain text once below the last page of the score in HTML and EPUB.
- `alt-text` describes the music on each page. The plugin adds the page number to each image description. Without `alt-text`, the description defaults to “Music example”.

If you used the prototype, change `fermata D4 held for four beats` to `fermata,alt-text:"D4 held for four beats"`. The old form now stops the build with the chapter and line number.

A misspelled part can turn into an empty score. The plugin checks that Fermata consumed the structural forms at the score, part and measure boundaries. It rejects zero parts and unclosed fences and identifies the chapter and opening line. A measure of rests is valid. Fermata interprets note properties and musical details, so this check won’t catch every spelling mistake. Use explicit forms such as `(time 4 4)` and `(clef :treble)`.

### What the downloads contain

[Fermata](https://github.com/music-comp/fermata) produces MusicXML. [Verovioxide](https://github.com/music-comp/verovioxide) loads that same XML and renders each page on a white background. Omit a key to leave it unspecified at the start or to continue the previous key later in the score. Omitting a key never cancels an earlier declaration.

The plugin restores declared key changes missing from Verovio’s MIDI export. It uses the score and the renderer’s measure timings, retaining other performance events and their timing. A final silent key change can extend the end-of-track marker. MIDI represents major and minor signatures, including Ionian and Aeolian equivalents. Other modes remain in MusicXML without a corresponding MIDI key event. For MIDI downloads with explicit keys, the plugin requires a track per part and an unambiguous timeline. It rejects signatures beyond seven sharps or flats and can reject expanded playback such as repeats when it can’t map measures reliably.

To edit a downloaded score with the separate Fermata 0.3.1 CLI, use the same key policy in both directions.

```sh
fermata import --key-policy explicit-only score.musicxml -o score.fm
fermata compile --key-policy explicit-only score.fm -o edited.musicxml
```

## Optional audio

Install FluidSynth and point `FERMATA_SOUNDFONT` at a readable local SoundFont bank. Run the following from the book root, substituting your bank’s path.

```sh
FERMATA_SOUNDFONT=/path/to/bank.sf2 mdbook build
```

The player uses a 44.1 kHz, 16-bit PCM WAV made from the same MIDI as the download. A missing synthesizer, a rejected bank or invalid WAV output fails the build. Leave the variable unset for downloads without audio. An EPUB-only build needs neither FluidSynth nor a SoundFont. It embeds the engraved pages with their descriptions and omits the player and downloads.

## Rebuilding a book

Keep the chapter Markdown in version control. Use a named source directory under the book root, with no symlinks. The default is `src`. A chapter’s path must be relative and cannot contain `..`. Draft chapters without a path stay unchanged.

For the default layout, add these entries to the book’s `.gitignore`.

```gitignore
/src/fermata-media/
/.mdbook-fermata.lock
/.mdbook-fermata-transaction/
/.mdbook-fermata-prepare-*/
```

Each preprocessor pass renders a score once per distinct MusicXML document. It stages a complete set of pages and downloads before replacing the last successful set. With both outputs enabled, either renderer prepares the same media for the book. Editing a score, removing its last use or switching audio off removes the obsolete files. Unrelated regular files and their permissions are preserved. A file under `src` can still be copied into HTML by mdBook, so keep private files outside that directory.

The plugin checks generated files against `src/fermata-media/.mdbook-fermata.md`. mdBook 0.5.4 skips this Markdown inventory when copying static assets. The plugin refuses to overwrite a modified file, replace an unrecognized directory of files or follow a symlink.

### Rebuilding an existing media directory

If you already have a nonempty `src/fermata-media` without the inventory, move that directory outside the book and keep it as a backup. Run `mdbook build` to regenerate the scores. Check the backup for your own files before deciding what to retain. Use the same approach for missing or edited generated files once you have ruled out an interrupted build. Edit the score in the chapter, since a downloaded or generated file is a separate copy.

### Recovering an interrupted build

Run one `mdbook build` at a time per book. The plugin locks its update, but mdBook copies files after the plugin exits. An interrupted directory swap can be recovered on the next run if the journal and files still match. A cleanup warning means the new generation is already in place. An interruption during preparation or cleanup may leave a private `.mdbook-fermata-prepare-*` directory outside the source tree. It won’t block the next build. Stop all builds and inspect the contents before removing an abandoned directory. If the plugin refuses an unfamiliar transaction, preserve the journal, backup and source files for inspection. This recovery covers process interruption during the plugin’s update. Use a clean output build for publication. Watch mode and recovery from a disk or power failure have not been verified.

## Command line

mdBook runs the preprocessor with JSON on standard input. Only the completed book goes to standard output. Diagnostics go to standard error. Run `mdbook-fermata --help` or `mdbook-fermata --version` for standalone information. The `supports` command exits with status 0 for `html` and `epub`, and 1 for other renderer names.

## Check a source build

Run these commands from the project root. The last command uses `cargo-llvm-cov` 0.9.4 and the Rust `llvm-tools-preview` component. It measures the plugin, including the executable exercised by the protocol tests. The measurement excludes examples, dependencies and the native renderer.

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --document-private-items
cargo llvm-cov --locked --bin mdbook-fermata --tests --fail-under-lines 95
```

With FluidSynth installed and `FERMATA_SOUNDFONT` set, run the real audio smoke test separately.

```sh
cargo test --locked test_optional_audio_preview -- --ignored
```

## License

The source is available under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for the native renderer and font credits. Check your SoundFont's terms before sharing recordings.

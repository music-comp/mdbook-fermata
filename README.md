# mdbook-fermata

Write a score once in a Markdown fence. HTML readers get the engraved pages, MusicXML and MIDI downloads, and an optional audio player. EPUB readers get the same page images and descriptions. Both formats work without client-side engraving or a network connection.

![mdBook chapter showing D4, G4, C5 and F5 in ascending fourths and then as a chord, with an audio player and MusicXML and MIDI links.](docs/images/four-notes-three-fourths.png)

## Four notes, three fourths

Try playing D4, G4, C5 and F5 one after the other. Then sound them together. Which note do you find yourself singing over the chord?

~~~~markdown
```fermata D4, G4, C5 and F5 in ascending fourths, then together
(score (part :piano
  (measure (time 4 4) (clef :treble)
    (note D4 :q) (note G4 :q) (note C5 :q) (note F5 :q))
  (measure (chord (D4 G4 C5 F5) :w))))
```
~~~~

The words after `fermata` describe the example for readers who use a screen reader. Give each example a clear description. Put the listening prompt in the surrounding prose.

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

From the checkout or unpacked source package, put mdBook and mdbook-epub on `PATH`. The example uses Cargo to run this copy of the preprocessor. It works with a custom `CARGO_TARGET_DIR` and needs no installed plugin.

```sh
cargo run --locked --example partials
mdbook build examples/engraving
```

The first command draws a separate Plotters figure showing why partials 17 and 18 are the first adjacent pair less than a semitone apart. Install Helvetica, Arial, Liberation Sans or DejaVu Sans for the labels. The second command builds the root lesson, the nested fourths study and the figure. Open `examples/engraving/book/html/index.html` or the book in `examples/engraving/book/epub/`.

## Scores and descriptions

Use a standalone fence with a complete score. Leave the fence out of lists and blockquotes. Backticks and tildes both work. A bare `fermata` fence gets the description “Music example”. The plugin numbers downloads within each chapter and uses your description for each image and audio player, even when several examples share a score.

A misspelled part can otherwise turn into an empty score. The plugin checks that Fermata consumed the structural forms at the score, part and measure boundaries. It rejects zero parts and unclosed fences and identifies the chapter and opening line. A measure of rests is valid. Fermata interprets note properties and musical details, so this check won’t catch every spelling mistake. Use explicit forms such as `(time 4 4)` and `(clef :treble)`.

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

### Migrating from the prototype

If you already have a nonempty `src/fermata-media` without the inventory, move that directory outside the book and keep it as a backup. Run `mdbook build` to regenerate the scores. Check the backup for your own files before deciding what to retain. Use the same approach for missing or edited generated files once you have ruled out an interrupted build. Edit the score in the chapter, since a downloaded or generated file is a separate copy.

### Recovering an interrupted build

Run one `mdbook build` at a time per book. The plugin locks its update, but mdBook copies files after the plugin exits. An interrupted directory swap can be recovered on the next run if the journal and files still match. A cleanup warning means the new generation is already in place. An interruption during preparation or cleanup may leave a private `.mdbook-fermata-prepare-*` directory outside the source tree. It won’t block the next build. Stop all builds and inspect the contents before removing an abandoned directory. If the plugin refuses an unfamiliar transaction, preserve the journal, backup and source files for inspection. This recovery covers process interruption during the plugin’s update. Use a clean output build for publication. Watch mode and recovery from a disk or power failure have not been verified.

## Command line

mdBook runs the preprocessor with JSON on standard input. Only the completed book goes to standard output. Diagnostics go to standard error. Run `mdbook-fermata --help` or `mdbook-fermata --version` for standalone information. The `supports` command exits with status 0 for `html` and `epub`, and 1 for other renderer names.

## Using an EPUB path helper

If an existing `epub-image-paths` preprocessor rewrites image paths, let it finish first. The score links are already relative to each chapter. Add the ordering constraint inside your existing plugin section.

```toml
[preprocessor.fermata]
command = "mdbook-fermata"
after = ["epub-image-paths"]
```

This order was tested in a copy of Open Tone Harmony with mdBook and mdbook-epub 0.5.4 and mdbook-mermaid 0.17.1. Version 0.17.1 warned that it was built against mdBook 0.5.0, but both formats built successfully. The older mdbook-mermaid 0.16.2 failed on that host’s input. Books without this helper can omit the `after` line.

## Check a source build

Run these commands from the project root. The last command uses `cargo-llvm-cov` 0.9.4 and the Rust `llvm-tools-preview` component. It measures the plugin, including the executable exercised by the protocol tests. The separate chart example, dependencies and native renderer are outside that percentage.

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

# mdbook-fermata

Write an example once in Markdown. The reader can see the score, hear a performance, open the MusicXML in a notation editor or take the MIDI into a DAW.

## Try the two-bar example

Play D⟨4⟩ one note at a time, then sound all four notes together.

~~~~markdown
```fermata D4, G4, C5 and F5 in ascending fourths, then together
(score (part :piano
  (measure (time 4 4) (clef :treble)
    (note D4 :q) (note G4 :q) (note C5 :q) (note F5 :q))
  (measure (chord (D4 G4 C5 F5) :w))))
```
~~~~

The words after `fermata` describe the music for readers using a screen reader. A bare fence also works and receives a “Music example” description. Use a standalone fence with a complete score. Fences inside lists or blockquotes and unclosed fences are rejected with a chapter and line. Put listening prompts outside the fence. Descriptions are escaped for image, audio and download labels. Download labels include the example number within the chapter.

Published chapter paths must be relative and cannot traverse outside the book. Draft chapters without a path remain unchanged. The plugin checks the score, part and measure forms for silently skipped structural input and rejects scores without parts. Rest-only scores and tuplets are supported. Note properties and musical semantics are validated by Fermata. This structural check cannot detect every misspelling inside a note or its properties.

Use the explicit `(time 4 4)` and `(clef :treble)` forms. The plugin uses Fermata 0.3.1 with the ExplicitOnly key policy. An omitted key makes no declaration and does not cancel an earlier key. An explicit key, including C major, is preserved.

To edit a downloaded score with the Fermata 0.3.1 CLI, use the same policy for import and recompilation.

```sh
fermata import --key-policy explicit-only score.musicxml -o score.fm
fermata compile --key-policy explicit-only score.fm -o edited.musicxml
```

## Command line

The preprocessor reads mdBook JSON from standard input and writes the completed book as JSON to standard output. Diagnostics go to standard error. mdBook can query support with `mdbook-fermata supports html` or `mdbook-fermata supports epub`. Other renderers are unsupported. Use `mdbook-fermata --help` and `mdbook-fermata --version` for quick inspection.

## Build locally

Install mdBook and mdbook-epub 0.5.4. Use a current Rust toolchain, CMake and a C++ compiler. The first build downloads and builds dependencies.

```sh
cargo install --root "$PWD/.tools" --locked --version 0.5.4 mdbook
cargo install --root "$PWD/.tools" --locked --version 0.5.4 mdbook-epub
```

From the repository root, put the installed tools on PATH and run the chart and book in order. The book invokes this checkout through Cargo and does not require an installed plugin.

```sh
export PATH="$PWD/.tools/bin:$PATH"
cargo run --locked --example partials
mdbook build examples/engraving
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

For a listening copy, install FluidSynth and set `FERMATA_SOUNDFONT` to the path of a local SoundFont before building. Leave it unset to omit the audio player. The HTML still offers both downloads.

Open [the first example](examples/engraving/book/html/index.html), [the D⟨4⟩ lesson](examples/engraving/book/html/lesson/index.html) or [the plot](examples/engraving/book/html/partials.html). The EPUB is in `examples/engraving/book/epub/`. No SoundFont is distributed. The preview uses a synthesizer timbre. Choose a reference instrument and confirm its redistribution terms before publishing audio.

## How the book build works

[mdBook preprocessors](https://rust-lang.github.io/mdBook/for_developers/preprocessors.html) receive the book before its format-specific renderers run. Like [mdbook-mermaid](https://github.com/badboy/mdbook-mermaid), the plugin recognises a named fence. It generates static assets during the build, so reading the notation requires no JavaScript.

1. [Fermata](https://github.com/music-comp/fermata) parses the score and emits MusicXML. Preserve that file as the reader's editable copy.
2. [Verovioxide](https://github.com/music-comp/verovioxide) 0.4.0 loads precisely that MusicXML and engraves a PNG per page. The plugin reconciles the native MIDI export with the score’s declared keys, including later changes. MIDI supports major and minor key signatures, including Ionian and Aeolian equivalents. Other modes remain in MusicXML and have no MIDI key event. Explicit signatures beyond seven sharps or flats, or ambiguous track or timeline mappings, are rejected. Scores with explicit keys require one rendered track per part. Repeats or other playback expansion can produce an ambiguous timeline and be rejected. The MIDI reconciliation preserves performance events and their timing. An end-of-track marker may move later to accommodate a trailing key declaration.
3. For HTML, the preprocessor links the MusicXML and MIDI and optionally uses FluidSynth to make a WAV from that MIDI. The browser can play the WAV without a MIDI synthesizer. EPUB embeds only the page images and alt text.
4. A separate [Plotters example](examples/partials.rs) creates an SVG master and a double-resolution PNG before mdBook starts. It exercises a second kind of illustration without adding plotting dependencies to the plugin binary.

## Trial integration with Open Tone Harmony

Put the compiled binary on PATH. In the OTH book with the existing image-path helper, add the following configuration for mdBook and mdbook-epub 0.5.4.

```toml
[preprocessor.fermata]
command = "mdbook-fermata"
after = ["epub-image-paths"]
```

The order matters. The plugin emits chapter-relative links for both renderers. The existing OTH helper can finish processing earlier image references before the score links are introduced. In a standalone book without that helper, omit the `after` line.

Keep the source Markdown in version control and ignore the generated `src/fermata-media/` directory and the book-root `.mdbook-fermata.lock`, `.mdbook-fermata-transaction/` and `.mdbook-fermata-prepare-*/` coordination paths. Use a named relative source directory without symlinks. The plugin records its owned files in `src/fermata-media/.mdbook-fermata.md`. mdBook 0.5.4 excludes Markdown from copied static assets.

Each build renders the requested scores afresh. The plugin stages a complete generation and preserves unrelated regular files and their permissions. It refuses modified owned files, conflicting destinations and symlinks. Remove or reconcile a modified owned file deliberately before retrying. Removing a score or disabling audio removes its obsolete owned assets. With HTML enabled, both renderer passes prepare the same downloads and optional audio. An EPUB-only book generates images without requiring a SoundFont.

Serialize whole `mdbook build` invocations for the same book. The plugin lock covers its own publication work, and mdBook copies assets after the plugin exits. An interrupted swap is recovered on the next invocation when the journal and recorded files validate. A cleanup warning means the new generation committed and the next run can finish cleanup. An interrupted preparation or cleanup can leave a private `.mdbook-fermata-prepare-*` directory. Inspect its contents and preserve any needed files before removing it manually while builds are stopped. If a journal or path is unrecognized, inspect and preserve its contents before manual recovery. Live preview and watch workflows remain unqualified.

## Before adopting it

- Try accidentals, tied voices, rests, multiple instruments, long examples and repeated figures. Check score spelling, event timing and layout across page breaks. Stress-test nested Markdown and live preview.
- Try a real EPUB reader, a phone, keyboard controls and the book's dark theme. Decide how EPUB readers should reach the downloads once a stable public base URL exists.
- Agree on engraving width, score numbering, reference timbre and audio size. Use a pinned font for publication plots. The trial looks up Helvetica locally.
- Check the resolved library versions and score output when changing dependencies. The historical audit is preserved on the planning branch.

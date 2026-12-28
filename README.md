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

The words after `fermata` describe the music for readers using a screen reader. A bare fence also works. Use a standalone fence with a complete score. Put listening prompts outside it.

Use the explicit `(time 4 4)` and `(clef :treble)` forms. With the tested Fermata revision, a measure written with `:time (4 4) :clef :treble` can appear identical while inheriting a C major declaration in its MusicXML. The example above makes no key claim.

## Build locally

The local trial has mdBook and mdbook-epub 0.5.4 in the ignored `.tools/bin` directory. On another machine, install those tools first. Use a current Rust toolchain, CMake and a C++ compiler. The first build downloads and builds dependencies.

```sh
cargo install --root "$PWD/.tools" --locked --version 0.5.4 mdbook
cargo install --root "$PWD/.tools" --locked --version 0.5.4 mdbook-epub
```

For a listening copy, install FluidSynth and set `FERMATA_SOUNDFONT` to a local SoundFont. This example uses the file available on the original Mac. Leave the variable unset to omit the audio player. The HTML still offers both downloads.

```sh
export FERMATA_SOUNDFONT="/opt/homebrew/share/fluid-synth/sf2/VintageDreamsWaves-v2.sf2"
./build-example.sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Open [the first example](example/book/html/index.html), [the D⟨4⟩ lesson](example/book/html/lesson/index.html) or [the plot](example/book/html/partials.html). The EPUB is in `example/book/epub/`. No SoundFont is distributed. The preview uses a synthesizer timbre. Choose a reference instrument and confirm its redistribution terms before publishing audio.

## How the book build works

[mdBook preprocessors](https://rust-lang.github.io/mdBook/for_developers/preprocessors.html) receive the book before its format-specific renderers run. Like [mdbook-mermaid](https://github.com/badboy/mdbook-mermaid), the plugin recognises a named fence. It generates static assets during the build, so reading the notation requires no JavaScript.

1. [Fermata](https://github.com/music-comp/fermata) parses the score and emits MusicXML. Preserve that file as the reader's editable copy.
2. [Verovioxide](https://github.com/music-comp/verovioxide) loads precisely that MusicXML, engraves a PNG per page and exports Standard MIDI. No re-entry of pitches is necessary.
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

Keep the source Markdown in version control and ignore the generated `src/fermata-media/` directory. Use a fresh build tree for publication. The prototype replaces files when their bytes change and does not remove old directories when examples are edited. A stale file can otherwise be copied into a later HTML build.

## Before adopting it

- Try accidentals, tied voices, rests, multiple instruments, long examples and repeated figures. Check score spelling, event timing and layout across page breaks. Stress-test nested Markdown and live preview.
- Try a real EPUB reader, a phone, keyboard controls and the book's dark theme. Decide how EPUB readers should reach the downloads once a stable public base URL exists.
- Agree on engraving width, score numbering, reference timbre and audio size. Use a pinned font for publication plots. The trial looks up Helvetica locally.
- Keep the Fermata Git revision pinned until a tested release is available. See [library findings and figure choices](audit/README.md).

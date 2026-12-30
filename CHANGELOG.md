# Changelog

## 0.1.0

First release of the Fermata score preprocessor for mdBook.

- Write a complete score in a standalone `fermata` fence. Use `caption` for visible text below the score and `alt-text` for image descriptions and player labels. These named options replace the prototype’s positional description.
- Render one PNG per page in HTML and EPUB. HTML adds editable MusicXML, a MIDI download and an optional FluidSynth player.
- Keep an unspecified key open with Fermata 0.3.1. Preserve explicit major and minor changes in the MIDI, including changes after the first bar.
- Reuse shared scores across chapters. Replace the book’s generated media as a set so editing or removing an example also removes its obsolete files.
- Build the included root and nested lessons with mdBook and mdbook-epub 0.5.4. Run the companion Plotters example with Cargo.

If you tried the prototype, check the [README](README.md) before rebuilding a book that already contains `fermata-media`.

# mdbook-fermata 0.1.0

Write a standalone Fermata score fence once and use the same musical source for engraved pages, editable MusicXML and MIDI. HTML can also offer a local FluidSynth listening preview. EPUB embeds the engraved pages with their descriptions.

This first release uses Fermata 0.3.1 and Verovioxide 0.4.0. Undeclared keys stay unspecified, and explicit major and minor key changes reach the MIDI downloads as well as the MusicXML, including changes after the opening bar.

Book rebuilds validate supported score placements and structural forms, replace marked generated assets as a complete set and preserve unrelated regular files. Interrupted updates have a checked recovery path. Images and audio use the author’s description. Download labels identify each example within its chapter.

The included Cargo example builds root and nested lessons plus a separate Plotters figure. The documented workflow uses `mdbook build` with mdBook and mdbook-epub 0.5.4. Building the plugin requires Rust 1.88 or newer and a C/C++ toolchain. Installing the separate EPUB backend requires Rust 1.96 or newer.

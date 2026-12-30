# Draft mdbook-fermata 0.1.0 release notes

Draft audience copy to reconcile against accepted Arc01–03 behavior before the local release handoff. This file is not a publication receipt.

Write a standalone Fermata score fence once and use the same musical source for engraved pages, MusicXML and MIDI. HTML can also offer a local FluidSynth listening preview. EPUB embeds the engraved pages with their descriptions.

The first release uses Fermata 0.3.1 and the Verovioxide 0.4.0 registry stack. Scores keep undeclared keys unspecified, and explicit major/minor key changes appear in the MIDI downloads as well as the MusicXML. The included Cargo example builds a root and nested lesson plus a separate Plotters figure.

Book rebuilds validate supported score placements and structural forms, manage only marked generated assets and preserve unrelated files. Descriptions label the images, downloads and optional audio controls. Platform, host, font and native-tool requirements belong in the final installation documentation.

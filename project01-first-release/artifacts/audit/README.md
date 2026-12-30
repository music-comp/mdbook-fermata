# OTH authoring trial

These are local candidate patches against the two source revisions below. Neither is required to build the plugin. Both were exercised in isolated checkouts on Apple Silicon. No version bumps, releases or changes to a published crate were made.

## Fermata

Base [fe33a126](https://github.com/music-comp/fermata/tree/fe33a126ef54a0f4a19b4288596b0246a458dfcf), workspace version 0.2.0. The [published 0.1.0 entry points](https://docs.rs/fermata/0.1.0/src/fermata/lib.rs.html#435-455) still contain placeholders. The trial pins the working Git revision and calls `parse` followed by `compile`.

A locked build failed with the original workspace lockfile. The optional renderer also pointed at a sibling checkout. [fermata.patch](fermata.patch) selects the released Verovioxide 0.3 dependency, limits the image codec dependency to PNG for the REPL, refreshes the lockfile and updates project links and the intended 0.2 usage example. Restricting the codecs removed the unused AVIF chain that brought in yanked core2 0.4.0. The README dependency example targets the proposed release.

On the candidate patch, 3,681 default tests passed and 3,680 passed with rendering enabled. Both configurations passed 60 doctests with 18 ignored. Cargo packaged and verified the crate. To repeat on a fresh checkout of the base revision, set TRIAL to the absolute path of this plugin.

```sh
git apply --check "$TRIAL/audit/fermata.patch"
git apply "$TRIAL/audit/fermata.patch"
cargo test --locked -p fermata
cargo test --locked -p fermata --features render
cargo package --locked --allow-dirty -p fermata
```

A separate language issue deserves review before release. An example written with measure keywords silently fell back to default attributes. Explicit time and clef forms avoided an unintended C major declaration. Add diagnostics and test nondefault metres and bass clefs before recommending shorthand to authors. The packaging patch leaves the language unchanged.

## Verovioxide

Base [b2692947](https://github.com/music-comp/verovioxide/tree/b2692947baf8cf62fb52e0c8fccd8db16ff5060b), version 0.3.0. The normal build with the pinned Verovio submodule passed 303 unit tests, 80 integration tests and 80 doctests. The standalone plugin uses the released 0.3.0 crate with its default features.

With only the optional prebuilt feature enabled the original build returned HTTP 404 for the old oxur v0.1.0 manifest. After correcting the URL, the 10 MiB client limit rejected the 27,898,560-byte macOS archive. [verovioxide.patch](verovioxide.patch) uses the [0.3.0 release](https://github.com/music-comp/verovioxide/releases/tag/0.3.0), matches its four targets, sets a 160 MiB bound for the largest archive and stages the verified versioned asset under the linker's conventional name in the build output directory. The original bundled cache stays separate.

```sh
git apply --check "$TRIAL/audit/verovioxide.patch"
git apply "$TRIAL/audit/verovioxide.patch"
cargo test --locked -p verovioxide-sys --no-default-features --features prebuilt
cargo test --locked -p verovioxide --features verovioxide-sys/prebuilt
```

The first command that runs tests disables the source fallback. Eight sys tests and one doctest passed. The second suite confirmed use of the cached prebuilt archive, then passed 303 unit tests, 80 integration tests and 80 doctests. Linux and Windows still need native verification. Preserve the explicit asset release pin until replacement archives are available.

## Book verification

The local plugin passed formatting, three tests and Clippy with warnings denied. One test checks the note-on pitches 62, 67, 72 and 77 on successive beats, then the four together on beat five. It also guards against an unintended key declaration. The standalone book built with and without a nested chapter path. Its two previews had nonzero sample peaks below clipping. No human listening assessment is implied.

A temporary archive of OTH release/0.2.x at a017dd1 also built with the example in Chapter 1, the existing theme, Mermaid and the EPUB helper. The nested chapter's relative HTML links resolved and its EPUB image was present in both the package and its manifest. Draft chapters were skipped, and Mermaid reported its existing mdBook 0.5.0 versus 0.5.4 build warning. The manuscript was left alone.

## Choose the illustration by what it must preserve

| Musical question | Rust approach | Evidence |
|---|---|---|
| How far apart are partials n and n + 1? | [Plotters](https://github.com/plotters-rs/plotters) with SVG output, then [resvg](https://github.com/linebender/resvg) for PNG | Built in this trial. The interval is 1200 log₂((n + 1) / n) cents. It first falls below 100 cents at n = 17. |
| Which stacks are neighbours under a stated rule? | [petgraph](https://docs.rs/petgraph/latest/petgraph/dot/index.html) for the graph and DOT output, then [layout-rs](https://github.com/nadavrot/layout) for automatic SVG layout | Candidate. Test edge labels, Unicode accidentals, overlapping edges and reproducibility on an OTH orbit. |
| Does distance or direction carry musical meaning? | Compute the coordinates from the theory and draw them directly with [svg](https://docs.rs/svg/latest/svg/) | Candidate for a Tonnetz or voice-leading geometry. Automatic layout may change the very relationship being taught. |

Keep data, captions and accessible descriptions beside each figure. Compare SVG at print size with the EPUB raster at phone width. Require a legible greyscale version. A second fence syntax can wait until we have one convincing figure of each kind.

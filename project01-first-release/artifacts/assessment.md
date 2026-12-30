# PoC assessment and release design

30 December 2026 · Source `bf2e2bdbe9aa58f1540d7dce58951d67d7ac18d3` · macOS arm64, rustc and Cargo 1.95.0, mdBook and mdbook-epub 0.5.4. These are the planner's local observations. Release acceptance still requires independent checks.

## What already works

The binary accepts an mdBook book on stdin, uses pulldown-cmark source offsets to replace named fences, and writes a Book as JSON. `src/main.rs:7–84` preserves intervening Markdown. Lines 96–172 compile once, load the XML into one toolkit, emit each PNG, then provide XML, MIDI and optional audio for HTML. The separate chart is useful in its own right. It shows where adjacent partials first fall less than a semitone apart.

I built fresh archives of the tracked tree with external target directories. The locked baseline passed `cargo fmt --all -- --check`, `cargo test --locked` (three tests) and `cargo clippy --locked --all-targets -- -D warnings`. The binary's `supports` returned 0 for html and epub, 1 for pdf. The original individual Cargo steps and `mdbook build example` produced both books.

For the root score and nested fourths lesson I resolved each distinct HTML link, checked PNG signatures and width 1400, XML note counts 1 and 8, absent keys, and MIDI headers. The chart PNG was 1920 pixels wide. For each of the three chapters I resolved the image inside the EPUB ZIP against the chapter path, checked membership in the OPF manifest and compared the embedded bytes to the HTML PNG. No WAV, MusicXML or MIDI files were present in the EPUB. The HTML theme repeats the same image for its lightbox and adds a favicon, so count distinct lesson targets rather than every image tag.

## Dependency decision

Each trial kept the same Rust source and fixture. Start each in a separate `git archive bf2e2bd`, with the existing lockfile. For changed variants replace the relevant manifest entries, resolve the altered graph in that copy, inspect `cargo tree --depth 1` and run `cargo test`. Offline resolution of individual changes also moved some platform-specific transitive versions. The table reports observed combinations, not perfectly identical locks.

| Fermata | Verovioxide | Result |
|---|---|---|
| Git `fe33a126` (0.2.0) | registry 0.3.0 | 3/3 pass |
| Same Git pin | local 0.4.0 | 3/3 pass |
| registry 0.3.0 | registry 0.3.0 | 2/3 pass, key assertion fails |
| registry 0.3.0 | local 0.4.0 | 2/3 pass, same failure. Both book builds still succeed. |

Local 0.4 means `~/lab/music-comp/verovioxide/.worktrees/release-0.4.x/crates/verovioxide` at `d5921289b257f8bb2769d19b689a6aea26972dca`, default features, `MACOSX_DEPLOYMENT_TARGET=13.3`. Use a path only in a disposable manifest. The builder, load, page count, typed PNG and MIDI file calls all compiled unchanged. The native build emitted a NULL-to-bool warning in vendored `editortoolkit_cmn.cpp:756`. Recheck it on released sources and report upstream if it persists. Local build success does not qualify the registry distribution.

### The missing key is meaningful

`fourths_in_time_and_together` fails at `src/main.rs:228`. Fermata 0.3.0 `src/lang/part.rs:287–352` fills an empty key list with fifths 0 and mode major even if the score supplies time and clef. `src/lib.rs:81–100` exposes only the compilation target. The plugin passes that XML to the toolkit and saves it unchanged. Both candidate score files contain the inserted key. The nested XML diff adds exactly that block. Its MIDI goes from 127 to 133 bytes. After accounting for the second track length, the only difference is `00 FF 59 02 00 00`, a zero-delta C-major key event. All original note events survive. A visual comparison alone would miss this.

**Recommendation for Duncan.** Let Fermata offer an opt-in compilation policy that leaves an omitted key unspecified while retaining required timing and clef defaults. This lets existing clients keep their defaults. The plugin can then request that policy and feed a single XML result to both the download and renderer. A new upstream action needs its own approval. If that API cannot ship in time, bring back a typed plugin adapter proposal using `lang::ast::MeasureElement::Key` and `lang::score::compile_fermata_score` before XML emission. It would have to distinguish an explicit opening key, a later key change and per-part defaults. Do not remove every zero-fifths key, edit XML strings, or waive the regression. Explicit C major and A minor are valid instructions.

Verovioxide 0.4 `src/toolkit.rs:1985,2154` offers `render_to_midi_bytes()`. The file method already calls it. Prefer those bytes for validation and download, with a temporary MIDI path only when FluidSynth needs it. Default bundled data and PNG suffice. The 0.4 migration notes specify verified bundled native source and a C++ compiler. Discard obsolete prebuilt advice from the old audit. Recheck the published safe, sys and data crates as a set.

### Successful build with an empty score

In a disposable fourths lesson I changed only `(part :piano` to `(bad-part :piano`. Both the original stack and the new pair built HTML and EPUB successfully and generated MusicXML with an empty `part-list` and zero parts. Fermata 0.3.0 `src/lang/score.rs:108–130` skips unknown lists. A positive page count at `src/main.rs:108` does not prove there was a score. In contrast, removing the closing parenthesis after the first `(note D4 :q)` failed the rehearsed layout build with `lesson/README.md:5 (fermata)`.

Arc02 should reject parsed scores with zero parts before engraving or writing assets. Keep a legitimate rest-only part as a positive control. Also test one valid and one misspelled part together. An empty check alone cannot catch partial loss. Require an upstream strict parse route or an explicit, reviewed boundary for unsupported input before claiming typo detection. Do not duplicate the DSL in a regular expression.

## Release risks and planned behavior

| Owner | Evidence at the PoC | Acceptance target |
|---|---|---|
| Arc01 · layout | `build-example.sh:3–8` assumes local tools and `target/debug`. `examples/partials.rs:10` and `src/main.rs:209` point to the singular directory. | The [first slice](../arc01-working-example/slice01-cargo-examples/slice-plan.md) gives the exact two-step workflow. No wrapper, manual binary copying or installed plugin required for the repository demo. |
| Arc02 · host protocol | `supports` filters renderers, direct input takes every non-HTML name down the image path. Chapter paths may be absent. The fence loop has no container-depth policy. | Keep ordinary prose, other fences, Unicode, punctuation and line numbers intact. Explicitly handle unsupported direct renderers, drafts, unclosed fences and list/quote nesting. Recommend rejecting unsupported score placements with chapter and line rather than breaking surrounding Markdown. Keep stdout JSON-only. |
| Arc02 · files | `save` at lines 86–94 discards all read errors. Atomicity is per file. The score-only folder identifier survives changes to audio, page count and renderer. Generated files were mode 0600 on this host, including HTML copies. | Separate absent files from errors. Prepare and validate a complete generation before switching it into use. Verify reader access under the supported hosting model. Cover interrupted builds, shrinking scores, duplicates, different labels and recovery. |
| Arc02 · audio | With local FluidSynth and VintageDreamsWaves-v2.sf2, both HTML lessons linked nonempty 44.1 kHz WAVs. Rebuilding with the variable unset removed both links yet left **two WAV files** under HTML output. | No stale audio in a published book. Inspect the actual output tree. Check missing tool, bad font, nonzero exit and malformed WAV. Validate RIFF/WAVE and audio frames beyond the current header test. No listening or redistribution clearance is claimed. |
| Arc03 · packaging | `publish = false`, Git-only Fermata, no declared license, description, repository or Rust minimum. Real checkout `cargo package --locked --offline --list` includes both patches, audit README and shell script. No CI workflow is tracked. | Use Apache-2.0 metadata matching LICENSE, confirm rights and native notices, test package contents, install and use outside the repo. Test Rust 1.88 as a lower bound from mdbook-core and mdbook-preprocessor 0.5.4, then declare the actual verified minimum. |

### Media ownership and failure recovery

The source tree doubles as mdBook's asset input. Treat `fermata-media` as a generated namespace with explicit ownership. Stage a complete desired set after collecting chapters. Reuse an engraving for repeated scores within one build and derive alt text and relative URLs per occurrence. Keep a union of assets required across renderer invocations. In particular, an EPUB pass must never erase HTML downloads. Respect the order in which mdBook invokes backends. Only remove obsolete files that can be proven plugin-owned, refuse unsafe paths or symlinks, and preserve unrelated files. Define failure and concurrent-build behavior before implementing cleanup. For publication, build from a fresh tree and verify the emitted files regardless of incremental behavior.

### Scope of the evidence

This is a focused release assessment. No fresh OTH manuscript build, other operating system, minimum compiler, live-preview session, reader accessibility review or published-plugin install was tested. The [historical notes](audit/README.md) document the prior OTH helper order and figure work. Retest against a disposable current OTH copy before advertising compatibility. Keep the source manuscript and both upstream repositories untouched.

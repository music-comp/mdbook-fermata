# Arc01 · A working example on releasable dependencies

**Closed at 28c8fdf after independent composition; current project authority continues into Arc02.** The [project](../project-plan.md) needs one example that readers can build from clean source and trust musically. Start with the existing lock so a folder migration cannot mask a musical change. Finish with a registry-only graph and the same lesson. [Ledger](ledger.md) · [Assessment](../artifacts/assessment.md)

## Sequence

1. [Cargo examples](slice01-cargo-examples/slice-plan.md) consolidates the book and plot, retires the wrapper, and removes historical files from source only after verifying their planning copy. The old stack stays pinned. This is usable before the upstream decisions.
2. [Published stack and key fidelity](slice02-published-stack/slice-plan.md) combines the former separate Fermata adoption and Verovioxide 0.4 qualification steps. Both registry releases now exist, and actual native code omits later MIDI key events despite correct XML. One coherent slice must connect ExplicitOnly, released 0.4 MIDI bytes, an independently authored focused key-event adapter and the full XML/MIDI/PNG/WAV composition. No old criterion is dropped. Primary oversight authors only src/midi.rs with the agreed interface; CC integrates and owns all other source. CDC reviews both actual authors' changes independently. Commit/index handoffs serialize. The original three-step design remains in Git history and the historical proposal below.

## Proposed Fermata API

Historical proposal and prototype context follow. Fermata 0.3.1 now provides the approved additive APIs and matching CLI flags. Slice01 is issued under the current project authorization; Slice02 will adopt the released API shown below after the layout migration.

```rust
let score = fermata::parse(source)?;
let xml = fermata::compile_with_key_policy(
    &score,
    fermata::CompileOptions::musicxml(),
    fermata::KeyPolicy::ExplicitOnly,
)?;
```

Use a non-exhaustive `KeyPolicy` enum with `DefaultToCMajor` as its default and `ExplicitOnly` as the opt-in. Expose the corresponding `fermata::lang::compile_with_key_policy(source, policy)` for direct source-to-IR consumers. Keep `compile`, `compile_to`, the public `CompileOptions { target }` literal, and existing language entry points source-compatible. The same policy applies to MusicXML and structural S-expression output. A missing key makes no assertion of tonality. It does not cancel a previous key.

At Fermata `b696b59` the measure compiler preserves explicit keys in order. Thread the choice through score and part compilation into `src/lang/part.rs::ensure_first_measure_has_attributes`, relative to the Fermata crate. Construct an empty fallback key list for `ExplicitOnly`. This addresses both a synthesized opening block and a partially specified one. Preserve divisions, time, clef, explicit opening keys and all later changes per part. Keep the source-context validation path for diagnostics. The plugin should use the resulting XML for both engraving and download.

**Local trial, 2026-12-30.** The baseline plugin failed the original no-key assertion against Fermata 0.3.0 and Verovioxide `d592128`. An isolated prototype passed 4,101 existing library tests and two extra integration tests covering both targets, both fallback paths, later changes, separate parts and diagnostic parity. The opt-in plugin passed all three original tests. Additional checks found no MIDI key event in the fourths lesson. Direct render controls for omitted, C major, A minor and G major yielded respectively no event, (0, major), (0, minor) and (1, major). These are planner observations on macOS, not independent acceptance.

**Editable import.** The current CLI recompiles through `src/import.rs:57` using the default policy. It rejected the key-unspecified fourths MusicXML on exact comparison. Using `ExplicitOnly` for that comparison succeeded. Recommend matching opt-in settings for both `fermata import` and `fermata compile` before advertising editable round trips. Keep the exact comparison. The source alone does not encode the caller's policy.

## Checks across slices

From a clean checkout without either sibling, use the resulting lock with `cargo tree --locked`, the source gates in the first slice and the complete book build. Compare the actual MusicXML download and renderer input. For D⟨4⟩ expect eight notes with four chord attacks at beat five, no inferred key declaration and correct chapter-relative links. Include a triplet check of three 320-division eighth notes per 960-division quarter. The registry combination remains unqualified until exercised together. Hand Arc02 the clean recipe, reusable fixtures and known edit/rebuild hazards.

CDC reviews each returned diff with its executable evidence. An independent reviewer or Duncan checks the composed arc, including unresolved findings. No upstream work or publication belongs to this arc.

## Version history

- v1.1 · 2026-12-30 · Recorded an isolated upstream API rehearsal and the import consequence for Slice02. All acceptance rows remain open.
- v1.0 · 2026-12-30 · Isolated the Cargo migration from the Fermata default-key decision and the registry readiness of Verovioxide.

- v1.2 · 2026-12-30 · Activated whole-arc execution, issued Slice01, and recorded released Fermata 0.3.1 as the API adoption input. Historical prototype observations remain unaccepted provenance, not current release evidence.

- v1.3 · 2026-12-30 · Slice01 accepted at 515380c. Consolidated formerly separate steps 2–3 into Slice02 because both releases exist and later MIDI-key fidelity requires coordinated native-byte repair. Preserve all A02/A03 and composition oracles; oversight-only midi.rs authorship is explicit.

- v1.4 · 2026-12-30 · Both slices and all A01–A05 complete at 28c8fdf with independent archive/native/audio and attributed oversight minimum/15-chapter composition. Protocol/media/reader and package/platform/coverage residuals handed onward; no release authority added.

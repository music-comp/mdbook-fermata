# Arc01 · A working example on releasable dependencies

**Next, pending implementation approval.** The [project](../project-plan.md) needs one example that readers can build from clean source and trust musically. Start with the existing lock so a folder migration cannot mask a musical change. Finish with a registry-only graph and the same lesson. [Ledger](ledger.md) · [Assessment](../artifacts/assessment.md)

## Sequence

1. [Cargo examples](slice01-cargo-examples/slice-plan.md) consolidates the book and plot, retires the wrapper, and removes historical files from source only after verifying their planning copy. The old stack stays pinned. This is usable before the upstream decisions.
2. **Author key intent and Fermata.** After the policy decision, keep the original absence check and add explicit C major, A minor, G major, later change and two-part controls. Inspect typed XML and per-track MIDI key events as well as pitches and attacks. Separate XML and MIDI assertions so one failure cannot hide the other. Resolve a released Fermata that can meet those requirements. A local candidate can establish feasibility. Never commit workstation paths. If upstream policy is still undecided, hold adoption and continue independent renderer work against Slice01.
3. **Verovioxide 0.4 and composition.** Recheck the actual release against the tested candidate. Switch the direct dependency when the safe crate and matching sys/data crates resolve from crates.io. Validate PNG, MIDI bytes and optional WAV on the same score. Keep Plotters/resvg development-only. This slice may start from Slice01, but final composition consumes Slice02 as well. Review lockfile and native build changes together, including deployment settings and diagnostics.

## Checks across slices

From a clean checkout without either sibling, use the resulting lock with `cargo tree --locked`, the source gates in the first slice and the complete book build. Compare the actual MusicXML download and renderer input. For D⟨4⟩ expect eight notes with four chord attacks at beat five, no inferred key declaration and correct chapter-relative links. Include a triplet check of three 320-division eighth notes per 960-division quarter. The registry combination remains unqualified until exercised together. Hand Arc02 the clean recipe, reusable fixtures and known edit/rebuild hazards.

CDC reviews each returned diff with its executable evidence. An independent reviewer or Duncan checks the composed arc, including unresolved findings. No upstream work or publication belongs to this arc.

## Version history

- v1.0 · 2026-12-30 · Isolated the Cargo migration from the Fermata default-key decision and the registry readiness of Verovioxide.

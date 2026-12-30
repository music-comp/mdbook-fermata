---
project: project01-first-release
status: closed
depends-on: ["Fermata 0.3.1 registry release", "Verovioxide 0.4.0 registry stack for final qualification"]
blocks: ["mdbook-fermata first public release"]
related: ["music-comp/fermata", "music-comp/verovioxide", "Open Tone Harmony"]
---

# First release of mdbook-fermata

An author writes one standalone `fermata` fence. A reader sees the engraved pages and a useful description in HTML and EPUB. HTML also supplies the editable MusicXML, MIDI and an optional listening preview. The example must make the same musical claims in all of them.

**The critical fixture is D4, G4, C5, F5, first in sequence and then together.** The author specifies a clef and metre but leaves the key open. A score can look right while telling a DAW that it is in C major. That was observed with Fermata 0.3.0 defaults; released 0.3.1 supplies the approved opt-in policy. The released renderer also requires a focused later-key MIDI repair, recorded in Arc01.

Read the [assessment and design](artifacts/assessment.md) for the tested combinations, first-release contract and risks. It preserves the evidence behind choices affecting several arcs. [Original OTH audit](artifacts/audit/README.md) is a verbatim historical snapshot from `bf2e2bd`, including both upstream patches. Its old paths and claims belong to that revision.

## Current execution authority

Duncan accepted and closed Project01 on 2026.12.30. Primary completed the authorized source fast-forward from bf2e2bd to abd2292 and push, then Duncan selected the exact original 1088×570 Navy screenshot and its placement immediately after the fence in “Try the two-bar example”. Final README-only cleanup removed unrelated Plotters discussion and retained the validated Open Tone Harmony helper order. Final pushed main is 6dffd94623430bc4645d10c6e0e0bf7fe5e7f968. CDC independently checked that remote ref, final README/package identity and screenshot; primary verified GitHub rendering. Planning will be pushed by primary after this local receipt commit.

All three arcs/five slices and primary review remain accepted. The historical a7ae62e local crate is superseded by the final 23-file, 105,136-byte package at 6dffd94, SHA256 7386daa4e4d6f3d7e31a715961876274d1e6cb27b0041707fdd0c79e78296c40. Exact-main [hosted CI](https://github.com/music-comp/mdbook-fermata/actions/runs/52851494973) was queued with no conclusion at CDC's read. P05 hosted evidence remains deferred; P07 public release awaits Duncan's final README review and explicit go-ahead. No tag/GitHub release/crates.io publication is authorized or claimed. Hosted success would not itself authorize publication.

Existing orphan planning worktree began at 4ce9d94. CDC owns planning; primary owns the closeout source/index and authorized external operations. CC's independent install/notes review is complete. Continue using separate scratch/target homes under `/private/tmp/mdbook-fermata-01.nh8iSvu0/`, CDC under `cdc/`. Never merge planning into source.

Approved requested role settings carried forward from Duncan: CDC OpenAI Sol 6.1 High, CC OpenAI Luna 6 High, primary Sofie oversight. Backend identity is unverified. Two-contributor arrangement with independent primary oversight of CDC-authored higher-scale planning. No CRC or new agent. Routine assignments/reviews proceed directly CDC↔CC with primary oversight informed. Required independent review, named commits with both trailers and CDC retrospectives apply at every closing scale. No repeated Duncan approval for routine sequencing.

The scoped Cargo-layout migration, registry Fermata 0.3.1 ExplicitOnly/Verovioxide 0.4.0 adoption and all local musical, reliability, native, reader and package checks have completed. Primary owns source closeout and external gate routing; CC has completed independent read-only installation/notes review; CDC maintains local review records. See [local closing report](closing-report.md) and [independent reconciliation](cdc-verification.md). The authorized README/screenshot followup is complete. No source implementation assignment is active.

## Historical scope and decisions

- Current authority covers assessment, local planning and a copy of the audit. The source checkout is unchanged at `bf2e2bdbe9aa58f1540d7dce58951d67d7ac18d3`. Future source work awaits Duncan's go-ahead. No upstream edits, merge, push, tag, release or publication is authorized here.
- Duncan confirmed **0.1.0** for the first plugin release. The private PoC still declares 0.0.1. Address the [upstream Fermata key policy](arc01-working-example/arc-plan.md#proposed-fermata-api) first. The API design and supported platforms remain proposed. Use mdBook and mdbook-epub 0.5.4 as the first verified host pair. Document only tested combinations.
- Retain self-contained scores, chapter-relative media, accessible labels and optional local FluidSynth. Plotters illustrates a separate teaching figure. Additional fence languages, arbitrary renderer support, EPUB playback/download hosting, bundled SoundFonts, automatic edits to OTH and prebuilt binary distribution are outside the proposed release.

## Roadmap

| Arc | Usable result and destination | Prerequisites and status |
|---|---|---|
| [01 · Working example](arc01-working-example/arc-plan.md) | One Cargo-native demo in the source repository, then faithful output on registry dependencies | Closed at 28c8fdf after registry/native/key/book/audio composition. |
| [02 · Reliable books](arc02-reliable-books/arc-plan.md) | A book author can rebuild, edit and publish without broken references, stale audio or partial media. Implement in the plugin, its tests and usage docs. | Closed technically at 40d8fde, including one material interrupted-preparation repair and actual reader/OTH/HTML/EPUB composition. |
| [03 · Installable release](arc03-installable-release/arc-plan.md) | A stranger installs the packaged binary, builds an unrelated book and verifies the release. Deliver the manifest, CI, docs, changelog and approved public artifacts. | Local endpoint closed at a7ae62e after actual crate/install/notes checks. Hosted exact-main CI and separately approved publication remain project gates. |

Plan later arcs in detail after reviewing the preceding result. The **first usable increment** is the two-command example on the present dependency graph. It can land independently of the upstream release. No slice was closed at the historical execution-opening cutoff; all five local slices now have technical closes and retrospectives.

## Later delivery checks

- **Arc02.** Test the executable with real stdin and renderer probes. Check malformed JSON, unrelated fences, Unicode, line context, nesting policy, zero parts, legitimate rests, explicit accidentals, ties, multiple instruments, duplicates and a page break. Keep diagnostics on stderr. Use a fresh book, edit it, rebuild it and fail a later chapter deliberately. Compare the actual media set with the accepted inventory after each step. Exercise optional audio both ways. Verify the EPUB package, keyboard use, phone-width readability, dark theme and a real reader. Retest the OTH helper order in a disposable copy before recommending it. Keep the manuscript unchanged.
- **Arc03.** Establish CI on Linux and macOS for the proposed support matrix, with the verified minimum and current stable, locked tests, examples, strict lint/docs and measured coverage. Document tool and font requirements. Check `cargo package --locked` and unpack the resulting crate. Run its tests and example, then `cargo install --locked --path <unpacked-crate> --root <clean-prefix>`. Build an external book with only that executable and the documented host tools. Complete the local dry run, changelog, release notes and provenance review. Hold external actions for Duncan. Once authorized, verify green CI at the exact release commit before tagging. Verify the public notes, registry checksum, VCS identity and a separate `cargo install --locked --version <release> mdbook-fermata` book build.

## Definition of done

The [project ledger](ledger.md) governs acceptance. Reproduce the complete path from clean install through root and nested chapters to downloadable and embedded assets. Demonstrate edits and failure recovery, explicit versus absent keys, note timing, real EPUB manifest resolution, and optional audio on and off. Demonstrate package contents and supported toolchains independently of sibling paths, existing media and developer caches. A dry run establishes local readiness. Only a separately authorized, verified public tag, GitHub notes and crates.io package complete the release goal.

## Workflow and authority

Historical planning-only workflow at initial creation: CDC + CC, with no implementer assigned and Autonomous Mode inactive. The current whole-project authorization and actual assignments above supersede that initial hold. A future CC works on a dedicated non-default source branch and returns its exact diff, commands and row evidence through Duncan. CDC reviews actual artifacts and independently reruns checks in `cdc-verification.md`. If CDC implements a change it needs another reviewer. Reconcile child ledgers and reproduce composition at each parent close, with independent review and Duncan's project acceptance. Surface contract or scope changes to Duncan before acting. Preserve each issued prompt and all failed and successful evidence needed for review.

## Version history

- v1.1 · 2026-12-30 · Duncan selected 0.1.0 and requested an upstream policy proposal before plugin work. No source change or publication authorized.
- v1.0 · 2026-12-30 · Initial roadmap grounded in the unreleased PoC, four dependency combinations and a temporary Cargo example rehearsal. Planning and archival copy only.

- v1.2 · 2026-12-30 · Duncan authorized all three arcs in Autonomous Mode through local 0.1.0 readiness. Source branch and role/writer boundaries recorded; published Fermata 0.3.1 and Verovioxide 0.4.0 replace unresolved release inputs, subject to actual composition checks. Slice01 issued on the original lock. P07 remains post-approval.

- v1.3 · 2026-12-30 · Arc01 Slice01 accepted; its remaining dependency steps consolidate without scope loss around the actual later-key MIDI omission. Primary oversight owns only src/midi.rs for the focused adapter, CC integrates, CDC independently reviews each author. Actual registry APIs confirm Fermata 0.3.1 and Verovioxide/sys/data 0.4.0 unyanked; native composition still requires proof.

- v1.4 · 2026-12-30 · Prospective Arc02 policy detailed after primary review, retaining complete-generation ownership/recovery, EPUB-only handling and exact structural validation scope. Audience release-note draft requested for later handoff at artifacts/release-notes.md. Arc03 remains local readiness only, with no tag before separately authorized green hosted main CI.

- v1.5 · 2026-12-30 · Arc01 qualified at 28c8fdf; Arc02 protocol/input issued and separate prospective audio module preparation assigned to oversight. Actual 85.52% interim coverage and archive-package allowlist gap retained for later gates. Arc03 primary source author will receive independent CC install/notes review plus CDC acceptance.

- v1.6 · 2026-12-30 · Arc02 protocol independently accepted; full lifecycle issued at 14:43 CST against 90dd160. Ownership/recovery/audio and final reader controls retained. Supported release workflow is mdbook build, no caching/watch guarantee. Host/compiler requirements are separately qualified by Arc03.

- v1.7 · 2026-12-30 · Prospective Arc03 source packet prepared while lifecycle executes, with primary source ownership, CC read-only installed/notes review and CDC independent distribution acceptance. No local tag; hosted platform/main CI and P07 remain post-approval.

- v1.8 · 2026-12-30 · All three arcs locally qualified through a7ae62e. Actual crate SHA256 b2aa35612a7ccfbabc45aa2ce623786aa3f7e1ec8b67bb94e28295ca9c0732a9, independent archive/crate/install/notes checks and corrected production coverage recorded. P01 final planning review, P05 hosted matrix and P07 acceptance/public verification remain open. No tag or remote action.

- v1.9 · 2026-12-30 · Primary independently accepted assembled project/child records and exact evidence at f87eb66, closing P01. Active local hold awaits Duncan with P05 hosted matrix and P07 only open. No new external authority or action.

- v2.0 · 2026-12-30 · Duncan accepted and closed Project01, authorized source merge plus main/planning pushes and requested README screenshot. Primary executes those actions. Hosted receipts remain pending; public release is separately deferred for Duncan's screenshot review. Historical a7ae62e package identity is retained and will be superseded by the screenshot revision.

- v2.1 · 2026-12-30 · Accepted project closeout completed on pushed main 6dffd94, with Duncan-selected original frame and requested placement plus final README cleanup. Exact final package and queued hosted CI recorded. Release awaits final README review and explicit go-ahead, not old screenshot selection or merge decisions.

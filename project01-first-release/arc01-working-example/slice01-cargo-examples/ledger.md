## Slice01 acceptance

All six rows independently accepted at 515380c; see cdc-verification.md.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Historical audit preserved off the source branch | Compare the original audit tree ID to `planning:project01-first-release/artifacts/audit`. Confirm removal of exactly the three tracked originals and obsolete README reference from the candidate. | serious | Duncan's layout decision | done | [Independent verification](cdc-verification.md) · reproduced |  |
| S02 | Single examples tree and no shell wrapper | Inspect Git rename diff, Cargo targets, tracked routes, README and ignore rules. Ensure unrelated old outputs survive and no new generated files appear in status. | correctness-grade | Requested cleanup | done | [Independent verification](cdc-verification.md) · reproduced |  |
| S03 | Rust example runs independently | Run the first documented command on clean input. Check SVG, PNG 1920×960, the 17→18 annotation, and the figure link. Test a separate target directory. | correctness-grade | Chart contract | done | [Independent verification](cdc-verification.md) · reproduced |  |
| S04 | Book uses this checkout | With no installed plugin and no target/debug on PATH, run the second command. Check root and nested HTML PNG, XML and MIDI links, lesson alt text, all three EPUB image targets and manifest membership. Inspect EPUB for stray media. | serious | Host contract | done | [Independent verification](cdc-verification.md) · reproduced |  |
| S05 | Original score and diagnostics remain intact | Run tests including the three originals before and after. Check exact fourths attacks, omitted key, unrelated Markdown and reported line. Exercise an invalid fence in a disposable copy. | serious | PoC regression tests | done | [Independent verification](cdc-verification.md) · reproduced |  |
| S06 | Reviewable source candidate | Run format, strict lint, locked build/tests, package listing and diff checks. Compare manifest and lock bytes, check fixture inclusion, tracked paths and worktree status. Return per-row evidence. | correctness-grade | Quality and packaging | done | [Independent verification](cdc-verification.md) · reproduced |  |

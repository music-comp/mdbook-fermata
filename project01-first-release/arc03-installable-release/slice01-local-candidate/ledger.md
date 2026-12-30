# Local candidate acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Manifest/version/license/notices/public docs describe actual 0.1.0 | Source diff, registry graph, license text/notice provenance, help/version and reviewed audience examples | serious | Release metadata | open | | No legal clearance inferred beyond actual source evidence |
| S02 | Portable figure/example and tested tool requirements work | Actual font choices/fallible path, packaged chart SVG/PNG and full root+nested demo, distinct plugin/host MSRVs | serious | User example / support contract | open | | Host tools separately installed |
| S03 | Local full gates and >=95% measured plugin source lines pass | Locked Rust 1.88/current tests/examples/lint/docs/format and actual coverage denominator, native/audio separately | correctness-grade | Project quality floor | open | | No weakened/excluded/ignored tests to inflate |
| S04 | Explicit package boundary survives non-Git built tree | Actual cargo package/list/unpack, exact fixtures/source/README/licenses/VCS, private/generated absence before/after demo | serious | Observed archive leak | open | | Marker .md excluded |
| S05 | Unpacked/installed candidate works independently | Package tests/example, clean-prefix cargo install --locked --path and unrelated nested book/HTML/EPUB/media checks | serious | Local installability | open | | Primary+CC+CDC actual attribution |
| S06 | CI definitions and local dry run are release-ready within scope | Inspect Linux/macOS minimum/current workflow, exact local command equivalence and dry-run abort result | serious | P05/P07 boundary | open | | Actual hosted CI/tag still pending approval |
| S07 | Exact final candidate and reviews reconcile with hold | CDC actual commit/archive/crate checks, CC installation/notes review, findings/retrospectives and version/checksum identities | serious | Autonomous acceptance | open | | No tag/remote/publication claim |

# Arc03 local composition

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01 | 0.1.0 source/docs/notices/example are coherent | Actual diff and manifest/license/host/font/MSRV review; verify examples and help/version | serious | Project P05/P06 | done | [Composition review](cdc-verification.md) | Supported claims match actual evidence |
| A02 | Quality/MSRV/native gates and >=95% measured plugin lines pass locally | Actual minimum/current tests/lint/docs/examples/coverage and relevant native cases | correctness-grade | Project P05 | done | [Composition review](cdc-verification.md) | Local macOS/toolchain/native evidence passes; hosted platform matrix remains project P05 |
| A03 | Actual package is complete and excludes generated/private artifacts | Explicit package list before/after builds, archive/no-Git case, VCS/source/checksum review, unpacked gates | serious | Project P06 | done | [Composition review](cdc-verification.md) | Own Markdown marker excluded too |
| A04 | Clean installed plugin serves demo and independent books | Isolated install path and real HTML/EPUB/assets/audio; independent CC review and CDC reproduction | serious | Project P03/P06 | done | [Composition review](cdc-verification.md) | No developer/sibling shortcuts |
| A05 | Local readiness and release hold are honestly reconciled | Child row walk, independent source/distribution composition, findings/retrospective and P05/P07 boundary | serious | Project P01/P07 | done | [Composition review](cdc-verification.md) | Local-ready only; P05 hosted/P07 explicitly open |

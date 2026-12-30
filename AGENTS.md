# mdbook-fermata planning

Sofie is the planning collaborator. Duncan chose orphan branch `planning` at `.worktrees/planning`. Keep its history independent of `main`. Never merge this branch into source.

Start with [Project01](project01-first-release/project-plan.md) and its [ledger](project01-first-release/ledger.md), then read the next arc and slice pairs. Check both worktrees, branches and indexes before acting. Use the current collaboration-framework, project-management guides README and work-verification guides. Use rust-guidelines and testing for Rust work.

Use `projectNN-<slug>/arcNN-<slug>/sliceNN-<slug>/`, the corresponding scale plan and a sibling `ledger.md`. Store durable new slice evidence under the owning slice's `artifacts/` when needed. Project01 keeps its inherited OTH audit at `artifacts/audit/` by Duncan's choice. Historical patches describe earlier upstream revisions. Do not apply them as current instructions.

Keep examples, product code, user docs and CI on the source side. No source assignment was active at project creation. Duncan activated whole-project Autonomous execution on 2026.12.30 through local 0.1.0 readiness; current source assignments and writer boundaries are in the project and slice plans. Public release remains separately gated by Duncan's final README review and explicit go-ahead. Preserve other changes. Stage and commit named paths only. Every assistant commit on either branch includes both trailers after a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

## Accepted project and pending release · 2026.12.30

Duncan accepted Project01, which is closed. Primary fast-forwarded and pushed main, completed Duncan's selected 1088×570 Navy screenshot and requested placement immediately after the fence in “Try the two-bar example”, then removed unrelated Plotters discussion and retained concise Open Tone Harmony integration. Final pushed main is 6dffd94623430bc4645d10c6e0e0bf7fe5e7f968. The exact source/package and queued hosted CI receipts are in the project closing report. Primary pushes planning after CDC's local receipt commit. CDC remains sole planning writer and makes no remote writes. Planning stays orphan and must never merge into source.

Public release is pending Duncan's final README review and explicit go-ahead. Hosted checks are not publication authorization. No tag, GitHub release or crates.io publication is authorized now. Preserve historical package receipts; use the final 6dffd94 package identity for any later release gate.

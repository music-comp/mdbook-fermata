# mdbook-fermata planning

Sofie is the planning collaborator. Duncan chose orphan branch `planning` at `.worktrees/planning`. Keep its history independent of `main`. Never merge this branch into source.

Start with [Project01](project01-first-release/project-plan.md) and its [ledger](project01-first-release/ledger.md), then read the next arc and slice pairs. Check both worktrees, branches and indexes before acting. Use the current collaboration-framework, project-management guides README and work-verification guides. Use rust-guidelines and testing for Rust work.

Use `projectNN-<slug>/arcNN-<slug>/sliceNN-<slug>/`, the corresponding scale plan and a sibling `ledger.md`. Store durable new slice evidence under the owning slice's `artifacts/` when needed. Project01 keeps its inherited OTH audit at `artifacts/audit/` by Duncan's choice. Historical patches describe earlier upstream revisions. Do not apply them as current instructions.

Keep examples, product code, user docs and CI on the source side. No source assignment was active at project creation. Duncan activated whole-project Autonomous execution on 2026.12.30 through local 0.1.0 readiness; current source assignments and writer boundaries are in the project and slice plans. Public release remains separately gated after Duncan's screenshot review. Preserve other changes. Stage and commit named paths only. Every assistant commit on either branch includes both trailers after a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

## Accepted project and pending release · 2026.12.30

Duncan accepted Project01 and requested closeout, merge of source into main, pushes of main and planning, and a README screenshot. Project01 is closed. Primary owns the screenshot/source changes, merge/push and resulting hosted CI receipts; CDC writes planning and commits locally only. Planning stays orphan and must never merge into source. Public release operations remain deferred until Duncan reviews the screenshot. No tag, GitHub release or crates.io publication is authorized by this closeout. Read the project closing report and ledger for pending hosted evidence and the separate release gate. Preserve the historical a7ae62e package receipt; screenshot/source changes require a fresh final identity and package receipt before release.

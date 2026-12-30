# mdbook-fermata development

Sofie collaborates with Duncan. Keep implementation, examples and user
documentation in the source checkout. Keep plans, historical research and
review records on the independent `planning` branch at `.worktrees/planning`.
Never merge planning into main.

Read `.worktrees/planning/AGENTS.md` and the relevant
`project01-first-release/project-plan.md`, `ledger.md`, and arc/slice plans
and ledgers there before scoped work. Check both worktrees and preserve
unrelated changes and generated outputs. Stage and commit named paths only.
Self-checks remain proposed until independently reviewed.

Every assistant-authored commit includes both trailers after a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

## First release

Follow the [Project01 plan](.worktrees/planning/project01-first-release/project-plan.md)
and [ledger](.worktrees/planning/project01-first-release/ledger.md) in the planning
worktree. Read the [local candidate plan](.worktrees/planning/project01-first-release/arc03-installable-release/slice01-local-candidate/slice-plan.md)
before release work. Local preparation stops before merge, push, tagging or
publication. Confirm current operator authority and exact green hosted CI before
tagging.

Use the locked registry dependencies. Run the checks in [README](README.md)
from this checkout. The 95% plugin line floor does not measure the native
renderer. Check real HTML and EPUB builds separately. Preserve existing author
files, including unmarked media directories. Use a disposable book when testing
recovery or the migration from the original prototype.

# Slice01 · Run the example from Cargo

**Proposed, unissued.** [Arc01](../arc-plan.md) · [Acceptance rows](ledger.md) · [Draft handoff](cc-prompt.md)

## Outcome

From the repository root, with mdBook and mdbook-epub 0.5.4 available on PATH, the author can run

```sh
cargo run --locked --example partials
mdbook build examples/engraving
```

Cargo runs the Rust chart example. mdBook runs the checkout's preprocessor via `cargo run --quiet --locked --bin mdbook-fermata --` in the example's book.toml. The final separator passes mdBook's renderer probe through to the plugin. The two commands give a clean split between figure generation and book compilation. A separately installed plugin still uses `command = "mdbook-fermata"` in a consumer book.

## Boundaries

Use `bf2e2bd` as the source baseline. Keep Cargo.toml, Cargo.lock, the Markdown lessons, musical semantics and host support unchanged. The existing test embeds the nested lesson at compile time. The plot writes an SVG master and double-resolution PNG. Both paths must move with the book. Preserve user-generated files left in the original ignored directories. Do not blindly move or delete that tree.

The three audit files are preserved at [project scope](../../artifacts/audit/README.md) by Duncan's explicit choice. The planning subtree must have Git tree ID `dced9f7230b156e60b8a7c1071eb0bc6156927b3` before removing those tracked files from source. The old patches remain historical. No new durable slice artifacts are expected. If a failure needs a durable specimen use this slice's `artifacts/` and reference it from the ledger.

## Readiness and exit

The planner rehearsed the moved book, compile-time lesson path, manifest-relative chart path and book command in a disposable archive. Three tests, strict Clippy, chart generation and both renderers passed with a custom target directory. HTML links and EPUB assets resolved. An unmatched parenthesis failed at `lesson/README.md:5`. This established the route. It did not exercise a committed migration, source ignore rules or release packaging. Those remain verification requirements.

The [draft](cc-prompt.md) supplies the source map, decision boundaries, test cases, intake and return requirements. A future CC will return one local candidate, with named changes only. CDC must inspect the actual diff and independently reproduce every row. The source branch, integration and any remote writes remain under Duncan's authority.

## Assignment history

No current assignment. Draft prepared 2026-12-30 for discussion. Do not start implementation until authorized and issued. Record the issue date, exact path, predecessor and disposition at that handoff.

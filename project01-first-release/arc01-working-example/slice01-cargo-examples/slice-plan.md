# Slice01 · Run the example from Cargo

**Closed and independently accepted at 515380c.** [Arc01](../arc-plan.md) · [Acceptance rows](ledger.md) · [Issued handoff](cc-prompt.md)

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

The [issued prompt](cc-prompt.md) supplies the source map, decision boundaries, test cases, intake and return requirements. CC will return one local candidate, with named changes only. CDC must inspect the actual diff and independently reproduce every row. The source branch, integration and any remote writes remain under Duncan's authority.

## Assignment history

Accepted assignment: `cc-prompt.md`, initial pass, issued 2026.12.30 to `/root/cc` under Duncan's whole-project Autonomous authorization. Source branch `project01-first-release`, bf2e2bd baseline. CDC `/root/cdc` independently reviews; primary oversight owns higher-scale gate. Prior draft was unissued and is finalized in place at this first issue. Preserve this prompt after dispatch; five refinement-pass limit. Temporary return/intake/logs go under `/private/tmp/mdbook-fermata-01.nh8iSvu0/cc/`; CDC transcribes useful closing evidence to canonical planning records. CC never edits planning.

## Issue readiness

CDC read the full existing packet, assessment, all baseline source/main/example/book/Markdown inputs and actual scoped Rust/Cargo guide sections. Audit source/planning trees both equal dced9f7230b156e60b8a7c1071eb0bc6156927b3; all three relative paths, modes and blob IDs match. Baseline Cargo.toml blob127e3f606e8e4b6099ff4fdbaa70c6ace18bd5d0 and Cargo.lock blobdd4087019b4414475037f88090e79327bc106ea5 fix the no-dependency-change oracle. Existing ignored outputs remain and must survive. mdBook/mdbook-epub 0.5.4 are available in source `.tools/bin`, with Rust 1.95.0. No Makefile exists; native Cargo commands in the prompt govern. PS-01/PS-15 and CG-B-03/CG-B-14 support one examples tree and explicit Cargo invocation; ID-13/ID-44 support fallible output and unchanged formatting. Concrete two-command and ZIP/link/MIDI tests in the issued prompt distinguish a real moved build from stale cached output. No consequential choice is unresolved for this slice.

2026.12.30 · Accepted after independent committed-archive Cargo/HTML/EPUB/diagnostic/package checks. No implementation review refinement. Historical first issue is preserved.

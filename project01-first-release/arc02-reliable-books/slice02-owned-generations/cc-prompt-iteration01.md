# Lifecycle refinement 01 · Complete private preparation before recovery publication

Issued 2026.12.30, current assignment after initial cc-prompt.md and candidate ffc748df66dab0c603134f5c55186370ced4fa6e. This is the first completed-implementation review repair pass; preserve all original scope/role/path/commit/coverage/reader/release constraints. Required-full this file, current sibling plan/ledger and initial prompt's ownership/transaction sections. Return actual readback and correction evidence to the same arc02-slice02-return.md, copying oversight. No user approval wait or broader investigation is needed; primary agreed the concrete repair below.

## Reproduced defect and affected rows

S01/S03 are unresolved for actual process interruption mid-staging. Current publish installs the recovery journal at the fixed transaction path before write_stage writes files directly. A killed write leaves a legitimate partial staged file whose digest differs from the final plan. recover requires subset(actual,new), so the next build fails 'modified transaction stage' and retains the blocking transaction. CDC reproduced on unchanged ffc748d production code with a scratch-only focused test constructing its legitimate journal+partial-file state; actual output retained at cdc/partial-stage-repro.log. The ordinary unit/process/book tests remain useful but did not prove this interruption case. Initial technical composition approval is not final acceptance of this unresolved row.

## Binding repair agreed with primary

Build the entire stage AND journal inside the private same-filesystem `.mdbook-fermata-prepare-*` TempDir outside book.src first. Validate complete staged snapshot and unchanged old source before atomically renaming that complete private directory to the fixed recovery transaction path. Only then perform current→backup and stage→current. This makes the recovery-visible stage complete by construction; do not weaken recover to delete modified/truncated recovery paths. Keep existing conservative snapshot/type/digest/ownership checks and all source/unowned preservation.

A crash during private preparation may leave partial private prepare directories, but they must never block later builds or appear in public outputs. Leave unknown/orphan private prepare directories untouched; a fresh unique TempDir can proceed. Do not scan/delete arbitrary matching prefixes or claim ownership by name alone. Document this bounded operator-visible residue. Regular preparation errors clean only the current process-owned TempDir; old namespace is unchanged. Once a complete transaction is installed, retain prior restore/finalize/postcommit-warning semantics and OS lock behavior. No cross-build cache.

Allowed changes src/media.rs, directly affected unit/integration tests and README.md; .gitignore only if the existing example private-state pattern needs adjustment. No audio.rs/midi.rs/manifest/version/CI/other source or planning edits. No new state framework or public fault hooks. Keep the existing exact major/minor/later/timing/reader controls and full fresh-tool failure path.

## Falsifiable correction checks

1. Verify operation order: fixed recovery transaction is absent during partial private staging; only a fully validated staged tree/journal is atomically exposed there.
2. Leave an orphan private prepare directory containing a realistic partial output and/or missing marker. A new actual publish/build succeeds, preserves that unknown orphan and unowned sentinel, and no orphan content enters source/HTML/EPUB.
3. Inject a regular partial-preparation failure and verify old marker/assets byte-identical with no fixed transaction blocking retry. Preserve the existing corrupted recovery-stage rejection: after repair a partial file inside the fixed transaction is not a legitimate generated crash state and stays conservatively refused.
4. Recheck current→backup interruption, committed-current/backup cleanup and cleanup-warning outcomes, known corruption/symlink/lock/unchanged-output behavior. Retain unaffected prior tests/evidence only with exact source/delta rationale; changed publication/recovery checks must execute fresh.
5. Run full locked unit/process tests, strict format/Clippy and actual real-book/audio/EPUB marker/private-state checks; provide actual coverage with explicit cargo-llvm-cov 0.9.4 path/toolchain identity. Final 95% production-source line gate remains binding; old 0.6.21 instrumentation misses the unit binary, not a source pass/fail oracle.

Return exact correction commit/diff and every affected S01–S08 disposition, original failure and fresh check results. CDC independently reviews the new ownership boundary and reproduces the corrected scenario; only then can source transfer to Arc03 occur. No push/merge/tag/publication.

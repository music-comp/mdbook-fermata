# Owned-generation slice close

2026.12.30 · Accepted 40d8fdeb1aca34cbca2544e4b8d33704f0c9807f. CC implemented lifecycle and integration, primary authored audio.rs, CDC independently reviewed both. All S01–S08 are done in the [ledger](ledger.md), supported by [two review passes](cdc-verification.md).

Authors can build a complete validated generation, preserve unrelated regular files and modes, remove obsolete owned media and recover checked interrupted swaps. Private incomplete preparation stays preserved and nonblocking outside source. Fresh identical bytes avoid churn, without caching tool failures. EPUB-only needs neither downloads nor synthesis. Supported workflow is mdbook build with serialized same-book builds; watch and power-loss durability are unqualified.

R01 was a real interrupted-stage recovery defect in ffc748d despite green ordinary gates. One repair pass corrected the ownership boundary at 40d8fde and added partial-preparation/corrupt-stage tests. CDC exact archive 25+10, format/lint/examples and primary real-host/reader/lock/OTH composition passed. Native audio was separately exercised, not inferred from an ignored prerequisite test. Generated Markdown ownership state is absent from copied HTML/EPUB.

Bubble-up: Arc03 must retain the 95% floor, finish package allowlisting/font/metadata/MSRV/CI definitions and install the actual crate. Full same-book host copying is outside the plugin lock; no cache/watch guarantee is claimed. No remote action, tag or upstream/manuscript edit. [Retrospective](cdc-retrospective.md).

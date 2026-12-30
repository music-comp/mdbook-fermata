# Slice02 clarification 01 · Native MIDI metadata boundary

Issued 2026.12.30 while the initial implementation pass is still active, following cc-prompt.md. This is the current preserved clarification, not a completed repair pass or reset of the five-refinement budget. Required-full: this file and current sibling slice-plan/ledger. The original issued prompt and all project/source authority, reading, named-path, commit, gate and return requirements continue unchanged except the precise metadata boundary below.

Oversight module commit 5fb1691602edbe50c26be37880c2a3824e16d6d0 owns src/midi.rs only. Its actual `render(&Toolkit, &ScorePartwise) -> Result<Vec<u8>>` accepts the initial prompt's mutable reference by ordinary coercion. Integrate the module without editing it; CDC independently reviews both authors.

For S03/S06, preserve every non-key performance event's absolute time and relative order. EndOfTrack is the explicit necessary exception: it may move later to accommodate a declared trailing key after native EOT. This does not permit note/controller/tempo/timing drift. The actual module's trailing-silence test demonstrates that metadata exception. Update README/test explanations accordingly.

Document supported MIDI metadata precisely. Major/Minor and Ionian/Aeolian map to the corresponding MIDI major/minor event; other modes cannot be encoded in MIDI's key meta event and are omitted without fabricating tonality, while their MusicXML remains faithful. More than seven sharps/flats and ambiguous part/measure/timeline mappings reject clearly. Repeats or other performance expansion may hit that explicit ambiguity boundary; do not advertise arbitrary repeat support without evidence. Exact absent/major/minor/later/per-part acceptance remains binding.

Record this current assignment and the clarification's effect in the same slice02-return.md. No new artifact or routine source churn is required. Run affected actual integration checks and retain original failure observations. Return to CDC and copy oversight. No source outside initial allowed CC paths, no planning or remote writes.

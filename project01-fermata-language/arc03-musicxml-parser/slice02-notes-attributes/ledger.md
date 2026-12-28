# M2 · Core notes, attributes and round trips — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | Parse traditional key signatures (fifths + mode) | Task 2.1 examples and parser tests | correctness-grade | V0010 L238 | open | |  |
| S002 | Parse time signatures (beats + beat-type, senza-misura) | Task 2.1 examples and parser tests | correctness-grade | V0010 L239 | open | |  |
| S003 | Parse clefs (sign + line + octave-change) | Task 2.1 examples and parser tests | correctness-grade | V0010 L240 | open | |  |
| S004 | Parse divisions | Task 2.1 examples and parser tests | correctness-grade | V0010 L241 | open | |  |
| S005 | Handle multiple keys/times/clefs for different staves | Task 2.1 examples and parser tests | correctness-grade | V0010 L242 | open | |  |
| S006 | Parse regular notes with pitch and duration | Task 2.2 examples and parser tests | correctness-grade | V0010 L490 | open | |  |
| S007 | Parse chord notes (with `<chord/>` flag) | Task 2.2 examples and parser tests | correctness-grade | V0010 L491 | open | |  |
| S008 | Parse grace notes (no duration) | Task 2.2 examples and parser tests | correctness-grade | V0010 L492 | open | |  |
| S009 | Parse cue notes | Task 2.2 examples and parser tests | correctness-grade | V0010 L493 | open | |  |
| S010 | Parse rests (with optional display position) | Task 2.2 examples and parser tests | correctness-grade | V0010 L494 | open | |  |
| S011 | Handle both `<rest>...</rest>` and `<rest/>` forms | Task 2.2 examples and parser tests | correctness-grade | V0010 L495 | open | |  |
| S012 | Parse tie start/stop | Task 2.3 examples and parser tests | correctness-grade | V0010 L611 | open | |  |
| S013 | Parse grace note attributes (slash, steal-time) | Task 2.3 examples and parser tests | correctness-grade | V0010 L612 | open | |  |
| S014 | Parse accidentals with all attributes | Task 2.3 examples and parser tests | correctness-grade | V0010 L613 | open | |  |
| S015 | Parse time modification (tuplet ratios) | Task 2.3 examples and parser tests | correctness-grade | V0010 L614 | open | |  |
| S016 | Parse beam values (begin, continue, end, forward/backward hook) | Task 2.4 examples and parser tests | correctness-grade | V0010 L684 | open | |  |
| S017 | Parse stem directions (up, down, none, double) | Task 2.4 examples and parser tests | correctness-grade | V0010 L685 | open | |  |
| S018 | Parse notehead shapes | Task 2.4 examples and parser tests | correctness-grade | V0010 L686 | open | |  |
| S019 | Parse dot elements | Task 2.4 examples and parser tests | correctness-grade | V0010 L687 | open | |  |
| S020 | `emit → parse → emit` produces identical XML | Task 2.5 examples and parser tests | correctness-grade | V0010 L931 | open | |  |
| S021 | Parsed IR matches original IR structure | Task 2.5 examples and parser tests | correctness-grade | V0010 L932 | open | |  |
| S022 | Double round-trip is stable | Task 2.5 examples and parser tests | correctness-grade | V0010 L933 | open | |  |
| S023 | Chord notes preserve `<chord/>` flag | Task 2.5 examples and parser tests | correctness-grade | V0010 L934 | open | |  |
| S024 | Accidentals round-trip correctly | Task 2.5 examples and parser tests | correctness-grade | V0010 L935 | open | |  |
| S025 | Dotted notes round-trip correctly | Task 2.5 examples and parser tests | correctness-grade | V0010 L936 | open | |  |

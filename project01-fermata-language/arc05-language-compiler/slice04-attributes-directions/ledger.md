# M4 · Keys, time, clefs, dynamics, tempo and articulations — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `(key c :major)` compiles to fifths=0, mode=major | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1225 | open | |  |
| S002 | `(key g :major)` compiles to fifths=1 | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1226 | open | |  |
| S003 | `(key f# :major)` compiles to fifths=6 | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1227 | open | |  |
| S004 | `(key bb :minor)` compiles to fifths=-5, mode=minor | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1228 | open | |  |
| S005 | `(key a :minor)` compiles to fifths=0, mode=minor | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1229 | open | |  |
| S006 | All modes compile correctly: major, minor, dorian, etc. | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1230 | open | |  |
| S007 | `(time 4 4)` compiles to beats="4", beat-type="4" | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1231 | open | |  |
| S008 | `(time :common)` includes Common symbol | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1232 | open | |  |
| S009 | `(clef :treble)` compiles to G clef on line 2 | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1233 | open | |  |
| S010 | `(clef :bass)` compiles to F clef on line 4 | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1234 | open | |  |
| S011 | All dynamics compile: pp, p, mp, mf, f, ff, sf, etc. | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1235 | open | |  |
| S012 | Wedges compile: cresc, dim | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1236 | open | |  |
| S013 | `(tempo :q 120)` compiles to metronome | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1237 | open | |  |
| S014 | All tests pass | Check the stated result against the compiler examples and tests | correctness-grade | V0025 L1238 | open | |  |

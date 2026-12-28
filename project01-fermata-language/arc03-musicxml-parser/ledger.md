# MusicXML parser — historical ledger

[Plan and change evidence](arc-plan.md) · [Source key](../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result. Child entries index scope only. Composition and any review of findings remain unverified.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A001 | M1 · Reader, value parsers and error positions | [Inspect milestone checks](slice01-reader-foundation/ledger.md) | correctness-grade | V0009 | open | | See slice for attested scope |
| A002 | M2 · Core notes, attributes and round trips | [Inspect milestone checks](slice02-notes-attributes/ledger.md) | correctness-grade | V0010 | open | | See slice for attested scope |
| A003 | M3 · Voice movement and navigation | [Inspect milestone checks](slice03-voices-barlines/ledger.md) | correctness-grade | V0011 | open | | See slice for attested scope |
| A004 | M4 · Direction and notation parsing | [Inspect milestone checks](slice04-directions-notations/ledger.md) | correctness-grade | V0012 | open | | See slice for attested scope |
| A005 | M5 · Lyrics, ornaments, technical marks, headers and integration | [Inspect milestone checks](slice05-extended-parsing/ledger.md) | correctness-grade | V0013 | open | | See slice for attested scope |
| A006 | **Phase 2 Complete:** All emitter tests pass | Pre-flight · inspect checklist and corresponding tests | correctness-grade | V0014 L12 | open | |  |
| A007 | **Repository Clean:** No uncommitted changes | Pre-flight · inspect checklist and corresponding tests | correctness-grade | V0014 L13 | open | |  |
| A008 | **Dependencies Ready:** `quick-xml = "0.37"` in Cargo.toml | Pre-flight · inspect checklist and corresponding tests | correctness-grade | V0014 L14 | open | |  |
| A009 | **Test Fixtures Available:** Sample MusicXML files in `tests/fixtures/` | Pre-flight · inspect checklist and corresponding tests | correctness-grade | V0014 L15 | open | |  |
| A010 | **Bootstrap Doc Reviewed:** Understand full project context | Pre-flight · inspect checklist and corresponding tests | correctness-grade | V0014 L16 | open | |  |
| A011 | **Task 1.1:** Module structure created | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L24 | open | |  |
| A012 | `src/musicxml/mod.rs` updated with `parse` export | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L25 | open | |  |
| A013 | `src/musicxml/parse.rs` created | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L26 | open | |  |
| A014 | `src/musicxml/reader.rs` created | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L27 | open | |  |
| A015 | `src/musicxml/values.rs` created | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L28 | open | |  |
| A016 | `ParseError` enum implemented with Display | Task 1.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L29 | open | |  |
| A017 | **Task 1.2:** XmlReader helper implemented | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L31 | open | |  |
| A018 | `new()` constructor | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L32 | open | |  |
| A019 | `next_event()` skips comments/PI | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L33 | open | |  |
| A020 | `read_text()` reads until end tag | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L34 | open | |  |
| A021 | `read_text_as<T>()` parses typed content | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L35 | open | |  |
| A022 | `skip_element()` handles nested elements | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L36 | open | |  |
| A023 | `get_attr()` and `get_optional_attr()` | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L37 | open | |  |
| A024 | `position()` for error reporting | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L38 | open | |  |
| A025 | Unit tests pass | Task 1.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L39 | open | |  |
| A026 | **Task 1.3:** Value parsers implemented | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L41 | open | |  |
| A027 | `parse_note_type_value()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L42 | open | |  |
| A028 | `parse_step()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L43 | open | |  |
| A029 | `parse_accidental_value()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L44 | open | |  |
| A030 | `parse_clef_sign()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L45 | open | |  |
| A031 | `parse_mode()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L46 | open | |  |
| A032 | `parse_yes_no()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L47 | open | |  |
| A033 | `parse_start_stop()` / `parse_start_stop_continue()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L48 | open | |  |
| A034 | `parse_beam_value()` / `parse_stem_value()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L49 | open | |  |
| A035 | `parse_bar_style()` / `parse_wedge_type()` | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L50 | open | |  |
| A036 | All unit tests pass | Task 1.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L51 | open | |  |
| A037 | **Task 1.4:** Top-level parsing skeleton | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L53 | open | |  |
| A038 | `parse_score()` handles XML declaration, DOCTYPE | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L54 | open | |  |
| A039 | Rejects `score-timewise` with helpful message | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L55 | open | |  |
| A040 | `parse_score_partwise()` extracts version | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L56 | open | |  |
| A041 | `parse_part_list()` with `score-part` and `part-group` | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L57 | open | |  |
| A042 | `parse_part()` and `parse_measure()` structure | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L58 | open | |  |
| A043 | Minimal score test passes | Task 1.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L59 | open | |  |
| A044 | **Task 2.1:** Attributes parsing | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L63 | open | |  |
| A045 | `parse_attributes()` with all children | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L64 | open | |  |
| A046 | `parse_key()` for traditional keys | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L65 | open | |  |
| A047 | `parse_time()` with beats/beat-type and senza-misura | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L66 | open | |  |
| A048 | `parse_clef()` with sign, line, octave-change | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L67 | open | |  |
| A049 | Multiple keys/times/clefs supported | Task 2.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L68 | open | |  |
| A050 | **Task 2.2:** Core note parsing | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L70 | open | |  |
| A051 | `parse_note()` handles all three variants | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L71 | open | |  |
| A052 | `parse_pitch()` with step, alter, octave | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L72 | open | |  |
| A053 | `parse_rest()` with display position | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L73 | open | |  |
| A054 | `parse_unpitched()` | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L74 | open | |  |
| A055 | Chord flag (`<chord/>`) handled | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L75 | open | |  |
| A056 | Empty element forms handled | Task 2.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L76 | open | |  |
| A057 | **Task 2.3:** Supporting note elements | Task 2.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L78 | open | |  |
| A058 | `parse_tie()` / `parse_tie_from_empty()` | Task 2.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L79 | open | |  |
| A059 | `parse_grace()` / `parse_grace_from_empty()` | Task 2.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L80 | open | |  |
| A060 | `parse_accidental()` | Task 2.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L81 | open | |  |
| A061 | `parse_time_modification()` | Task 2.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L82 | open | |  |
| A062 | **Task 2.4:** Visual note elements | Task 2.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L84 | open | |  |
| A063 | `parse_beam()` | Task 2.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L85 | open | |  |
| A064 | `parse_stem()` | Task 2.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L86 | open | |  |
| A065 | `parse_notehead()` | Task 2.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L87 | open | |  |
| A066 | `parse_dot()` / `parse_dot_from_empty()` | Task 2.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L88 | open | |  |
| A067 | **Task 2.5:** Round-trip test | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L90 | open | |  |
| A068 | `emit → parse → emit` produces identical XML | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L91 | open | |  |
| A069 | IR equality preserved through round-trip | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L92 | open | |  |
| A070 | Double round-trip stable | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L93 | open | |  |
| A071 | Chords round-trip correctly | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L94 | open | |  |
| A072 | Accidentals round-trip correctly | Task 2.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L95 | open | |  |
| A073 | **Task 3.1:** Backup and Forward | Task 3.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L99 | open | |  |
| A074 | `parse_backup()` with duration | Task 3.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L100 | open | |  |
| A075 | `parse_forward()` with duration, voice, staff | Task 3.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L101 | open | |  |
| A076 | **Task 3.2:** Barline parsing | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L103 | open | |  |
| A077 | `parse_barline()` with location attribute | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L104 | open | |  |
| A078 | `parse_bar_style_element()` | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L105 | open | |  |
| A079 | `parse_repeat()` / `parse_repeat_from_empty()` | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L106 | open | |  |
| A080 | `parse_ending()` with number, type, text | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L107 | open | |  |
| A081 | `parse_segno()` / `parse_coda()` | Task 3.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L108 | open | |  |
| A082 | **Task 3.3:** Multi-voice test passes | Task 3.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L110 | open | |  |
| A083 | Two-voice measure parses correctly | Task 3.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L111 | open | |  |
| A084 | Voice assignments preserved | Task 3.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L112 | open | |  |
| A085 | Backup duration correct | Task 3.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L113 | open | |  |
| A086 | **Task 3.4:** Repeat/volta test passes | Task 3.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L115 | open | |  |
| A087 | Forward/backward repeats parse | Task 3.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L116 | open | |  |
| A088 | Volta endings parse (start, stop, discontinue) | Task 3.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L117 | open | |  |
| A089 | Segno and coda markers parse | Task 3.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L118 | open | |  |
| A090 | **Task 4.1:** Direction container | Task 4.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L122 | open | |  |
| A091 | `parse_direction()` with placement | Task 4.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L123 | open | |  |
| A092 | `parse_direction_type()` dispatcher | Task 4.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L124 | open | |  |
| A093 | `parse_offset()`, voice, staff | Task 4.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L125 | open | |  |
| A094 | **Task 4.2:** Dynamics | Task 4.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L127 | open | |  |
| A095 | `parse_dynamics()` all standard levels | Task 4.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L128 | open | |  |
| A096 | Compound dynamics (sfz, fp, etc.) | Task 4.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L129 | open | |  |
| A097 | `other-dynamics` with custom text | Task 4.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L130 | open | |  |
| A098 | **Task 4.3:** Wedge and Metronome | Task 4.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L132 | open | |  |
| A099 | `parse_wedge()` with type, number, niente | Task 4.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L133 | open | |  |
| A100 | `parse_metronome()` with beat-unit, per-minute | Task 4.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L134 | open | |  |
| A101 | Dotted beat units handled | Task 4.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L135 | open | |  |
| A102 | **Task 4.4:** Notations container | Task 4.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L137 | open | |  |
| A103 | `parse_notations()` dispatcher | Task 4.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L138 | open | |  |
| A104 | `parse_tied()` start/stop/continue | Task 4.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L139 | open | |  |
| A105 | `parse_slur()` with number | Task 4.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L140 | open | |  |
| A106 | `parse_tuplet()` with bracket, show-number | Task 4.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L141 | open | |  |
| A107 | **Task 4.5:** Articulations and Fermata | Task 4.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L143 | open | |  |
| A108 | `parse_articulations()` all types | Task 4.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L144 | open | |  |
| A109 | `parse_fermata()` with shape | Task 4.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L145 | open | |  |
| A110 | `parse_ornaments()` with trills, turns, mordents | Task 4.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L146 | open | |  |
| A111 | `parse_technical()` with fingering, bowing | Task 4.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L147 | open | |  |
| A112 | **Task 5.1:** Lyrics | Task 5.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L151 | open | |  |
| A113 | `parse_lyric()` with syllabic, text | Task 5.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L152 | open | |  |
| A114 | `parse_extend()` for melismas | Task 5.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L153 | open | |  |
| A115 | Multiple verse numbers | Task 5.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L154 | open | |  |
| A116 | Laughing/humming elements | Task 5.1 · inspect checklist and corresponding tests | correctness-grade | V0014 L155 | open | |  |
| A117 | **Task 5.2:** Complete ornaments | Task 5.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L157 | open | |  |
| A118 | All trill-sound attributes | Task 5.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L158 | open | |  |
| A119 | Mordent long attribute | Task 5.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L159 | open | |  |
| A120 | Tremolo with marks count | Task 5.2 · inspect checklist and corresponding tests | correctness-grade | V0014 L160 | open | |  |
| A121 | **Task 5.3:** Complete technical | Task 5.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L162 | open | |  |
| A122 | Harmonic (natural, artificial) | Task 5.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L163 | open | |  |
| A123 | Fret and string numbers | Task 5.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L164 | open | |  |
| A124 | Hammer-on, pull-off, tap | Task 5.3 · inspect checklist and corresponding tests | correctness-grade | V0014 L165 | open | |  |
| A125 | **Task 5.4:** Score header | Task 5.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L167 | open | |  |
| A126 | `parse_work()` with work-number, work-title | Task 5.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L168 | open | |  |
| A127 | `parse_identification()` with creators, rights | Task 5.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L169 | open | |  |
| A128 | `parse_encoding()` with software, date, supports | Task 5.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L170 | open | |  |
| A129 | `parse_credit()` with credit-words | Task 5.4 · inspect checklist and corresponding tests | correctness-grade | V0014 L171 | open | |  |
| A130 | **Task 5.5:** Integration test suite | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L173 | open | |  |
| A131 | All fixture round-trips pass | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L174 | open | |  |
| A132 | Real-world exports parse (MuseScore, Finale) | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L175 | open | |  |
| A133 | Complex tuplets test | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L176 | open | |  |
| A134 | Multi-verse lyrics test | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L177 | open | |  |
| A135 | Full header test | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L178 | open | |  |
| A136 | Error message tests | Task 5.5 · inspect checklist and corresponding tests | correctness-grade | V0014 L179 | open | |  |
| A137 | Parse valid MusicXML 4.0 partwise | `test_parse_minimal_score` | serious | V0014 L189 | open | |  |
| A138 | Reject score-timewise with message | `test_reject_score_timewise` | serious | V0014 L190 | open | |  |
| A139 | Round-trip fidelity | `test_round_trip_*` | serious | V0014 L191 | open | |  |
| A140 | Parse all note variants | `test_parse_note_*` | serious | V0014 L192 | open | |  |
| A141 | Parse multi-voice scores | `test_parse_two_voices` | serious | V0014 L193 | open | |  |
| A142 | Parse repeat structures | `test_parse_repeats` | serious | V0014 L194 | open | |  |
| A143 | Parse dynamics and directions | `test_parse_dynamics` | serious | V0014 L195 | open | |  |
| A144 | Parse notations (slurs, ties) | `test_parse_notations` | serious | V0014 L196 | open | |  |
| A145 | Parse lyrics | `test_parse_lyrics` | serious | V0014 L197 | open | |  |
| A146 | Parse score header | `test_parse_full_header` | serious | V0014 L198 | open | |  |
| A147 | Error messages include byte position | All ParseError variants | serious | V0014 L204 | open | |  |
| A148 | Error messages are descriptive | Manual review | serious | V0014 L205 | open | |  |
| A149 | Unknown elements skipped gracefully | No panics on unknown | serious | V0014 L206 | open | |  |
| A150 | Memory efficient | No full DOM load | serious | V0014 L207 | open | |  |
| A151 | Code is idiomatic Rust | Clippy clean | serious | V0014 L208 | open | |  |
| A152 | Public API documented | `cargo doc` | serious | V0014 L209 | open | |  |
| A153 | Hand-written parse | `twinkle.musicxml` | serious | V0014 L215 | open | |  |
| A154 | Hand-written round-trip | `twinkle.musicxml` | serious | V0014 L215 | open | |  |
| A155 | MuseScore 4 parse | `musescore_export.musicxml` | serious | V0014 L216 | open | |  |
| A156 | MuseScore 4 round-trip | `musescore_export.musicxml` | serious | V0014 L216 | open | |  |
| A157 | Finale parse | `finale_export.musicxml` | serious | V0014 L217 | open | |  |
| A158 | Finale round-trip | `finale_export.musicxml` | serious | V0014 L217 | open | |  |
| A159 | Sibelius parse | `sibelius_export.musicxml` | serious | V0014 L218 | open | |  |
| A160 | Sibelius round-trip | `sibelius_export.musicxml` | serious | V0014 L218 | open | |  |
| A161 | LilyPond parse | `lilypond_export.musicxml` | serious | V0014 L219 | open | |  |
| A162 | LilyPond round-trip | `lilypond_export.musicxml` | serious | V0014 L219 | open | |  |
| A163 | 1. Run All Tests | Inspect final validation steps below | correctness-grade | V0014 L225 | open | |  |
| A164 | 2. Run Clippy | Inspect final validation steps below | correctness-grade | V0014 L233 | open | |  |
| A165 | 3. Generate Documentation | Inspect final validation steps below | correctness-grade | V0014 L241 | open | |  |
| A166 | 4. Manual Validation | Inspect final validation steps below | correctness-grade | V0014 L249 | open | |  |
| A167 | 5. Update Bootstrap Document | Inspect final validation steps below | correctness-grade | V0014 L258 | open | |  |
| A168 | All milestone checklists complete | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L324 | open | |  |
| A169 | All success criteria met | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L325 | open | |  |
| A170 | All tests pass | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L326 | open | |  |
| A171 | Documentation updated | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L327 | open | |  |
| A172 | Bootstrap document updated | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L328 | open | |  |
| A173 | Code reviewed and merged | Sign-off · inspect checklist and corresponding tests | correctness-grade | V0014 L329 | open | |  |


---

**Historical source** `crates/design/dev/0014-phase-3-checklist-success-criteria.md` · original lines 1–333. Historical instructions and check marks carry no current authority.

# Phase 3: Checklist & Success Criteria

> **Document Series:** 7 of 7
> **Purpose:** Final validation and handoff

---

## Pre-Flight Checklist

### Before Starting Phase 3

- [ ] **Phase 2 Complete:** All emitter tests pass
- [ ] **Repository Clean:** No uncommitted changes
- [ ] **Dependencies Ready:** `quick-xml = "0.37"` in Cargo.toml
- [ ] **Test Fixtures Available:** Sample MusicXML files in `tests/fixtures/`
- [ ] **Bootstrap Doc Reviewed:** Understand full project context

---

## Milestone Checklists

### Milestone 1: Foundation ✓

- [ ] **Task 1.1:** Module structure created
  - [ ] `src/musicxml/mod.rs` updated with `parse` export
  - [ ] `src/musicxml/parse.rs` created
  - [ ] `src/musicxml/reader.rs` created
  - [ ] `src/musicxml/values.rs` created
  - [ ] `ParseError` enum implemented with Display

- [ ] **Task 1.2:** XmlReader helper implemented
  - [ ] `new()` constructor
  - [ ] `next_event()` skips comments/PI
  - [ ] `read_text()` reads until end tag
  - [ ] `read_text_as<T>()` parses typed content
  - [ ] `skip_element()` handles nested elements
  - [ ] `get_attr()` and `get_optional_attr()`
  - [ ] `position()` for error reporting
  - [ ] Unit tests pass

- [ ] **Task 1.3:** Value parsers implemented
  - [ ] `parse_note_type_value()`
  - [ ] `parse_step()`
  - [ ] `parse_accidental_value()`
  - [ ] `parse_clef_sign()`
  - [ ] `parse_mode()`
  - [ ] `parse_yes_no()`
  - [ ] `parse_start_stop()` / `parse_start_stop_continue()`
  - [ ] `parse_beam_value()` / `parse_stem_value()`
  - [ ] `parse_bar_style()` / `parse_wedge_type()`
  - [ ] All unit tests pass

- [ ] **Task 1.4:** Top-level parsing skeleton
  - [ ] `parse_score()` handles XML declaration, DOCTYPE
  - [ ] Rejects `score-timewise` with helpful message
  - [ ] `parse_score_partwise()` extracts version
  - [ ] `parse_part_list()` with `score-part` and `part-group`
  - [ ] `parse_part()` and `parse_measure()` structure
  - [ ] Minimal score test passes

### Milestone 2: Core Note & Attributes ✓

- [ ] **Task 2.1:** Attributes parsing
  - [ ] `parse_attributes()` with all children
  - [ ] `parse_key()` for traditional keys
  - [ ] `parse_time()` with beats/beat-type and senza-misura
  - [ ] `parse_clef()` with sign, line, octave-change
  - [ ] Multiple keys/times/clefs supported

- [ ] **Task 2.2:** Core note parsing
  - [ ] `parse_note()` handles all three variants
  - [ ] `parse_pitch()` with step, alter, octave
  - [ ] `parse_rest()` with display position
  - [ ] `parse_unpitched()`
  - [ ] Chord flag (`<chord/>`) handled
  - [ ] Empty element forms handled

- [ ] **Task 2.3:** Supporting note elements
  - [ ] `parse_tie()` / `parse_tie_from_empty()`
  - [ ] `parse_grace()` / `parse_grace_from_empty()`
  - [ ] `parse_accidental()`
  - [ ] `parse_time_modification()`

- [ ] **Task 2.4:** Visual note elements
  - [ ] `parse_beam()`
  - [ ] `parse_stem()`
  - [ ] `parse_notehead()`
  - [ ] `parse_dot()` / `parse_dot_from_empty()`

- [ ] **Task 2.5:** Round-trip test
  - [ ] `emit → parse → emit` produces identical XML
  - [ ] IR equality preserved through round-trip
  - [ ] Double round-trip stable
  - [ ] Chords round-trip correctly
  - [ ] Accidentals round-trip correctly

### Milestone 3: Voice, Barlines, Navigation ✓

- [ ] **Task 3.1:** Backup and Forward
  - [ ] `parse_backup()` with duration
  - [ ] `parse_forward()` with duration, voice, staff

- [ ] **Task 3.2:** Barline parsing
  - [ ] `parse_barline()` with location attribute
  - [ ] `parse_bar_style_element()`
  - [ ] `parse_repeat()` / `parse_repeat_from_empty()`
  - [ ] `parse_ending()` with number, type, text
  - [ ] `parse_segno()` / `parse_coda()`

- [ ] **Task 3.3:** Multi-voice test passes
  - [ ] Two-voice measure parses correctly
  - [ ] Voice assignments preserved
  - [ ] Backup duration correct

- [ ] **Task 3.4:** Repeat/volta test passes
  - [ ] Forward/backward repeats parse
  - [ ] Volta endings parse (start, stop, discontinue)
  - [ ] Segno and coda markers parse

### Milestone 4: Directions & Notations ✓

- [ ] **Task 4.1:** Direction container
  - [ ] `parse_direction()` with placement
  - [ ] `parse_direction_type()` dispatcher
  - [ ] `parse_offset()`, voice, staff

- [ ] **Task 4.2:** Dynamics
  - [ ] `parse_dynamics()` all standard levels
  - [ ] Compound dynamics (sfz, fp, etc.)
  - [ ] `other-dynamics` with custom text

- [ ] **Task 4.3:** Wedge and Metronome
  - [ ] `parse_wedge()` with type, number, niente
  - [ ] `parse_metronome()` with beat-unit, per-minute
  - [ ] Dotted beat units handled

- [ ] **Task 4.4:** Notations container
  - [ ] `parse_notations()` dispatcher
  - [ ] `parse_tied()` start/stop/continue
  - [ ] `parse_slur()` with number
  - [ ] `parse_tuplet()` with bracket, show-number

- [ ] **Task 4.5:** Articulations and Fermata
  - [ ] `parse_articulations()` all types
  - [ ] `parse_fermata()` with shape
  - [ ] `parse_ornaments()` with trills, turns, mordents
  - [ ] `parse_technical()` with fingering, bowing

### Milestone 5: Extended Features ✓

- [ ] **Task 5.1:** Lyrics
  - [ ] `parse_lyric()` with syllabic, text
  - [ ] `parse_extend()` for melismas
  - [ ] Multiple verse numbers
  - [ ] Laughing/humming elements

- [ ] **Task 5.2:** Complete ornaments
  - [ ] All trill-sound attributes
  - [ ] Mordent long attribute
  - [ ] Tremolo with marks count

- [ ] **Task 5.3:** Complete technical
  - [ ] Harmonic (natural, artificial)
  - [ ] Fret and string numbers
  - [ ] Hammer-on, pull-off, tap

- [ ] **Task 5.4:** Score header
  - [ ] `parse_work()` with work-number, work-title
  - [ ] `parse_identification()` with creators, rights
  - [ ] `parse_encoding()` with software, date, supports
  - [ ] `parse_credit()` with credit-words

- [ ] **Task 5.5:** Integration test suite
  - [ ] All fixture round-trips pass
  - [ ] Real-world exports parse (MuseScore, Finale)
  - [ ] Complex tuplets test
  - [ ] Multi-verse lyrics test
  - [ ] Full header test
  - [ ] Error message tests

---

## Success Criteria

### Functional Requirements

| Requirement | Test | Status |
|-------------|------|--------|
| Parse valid MusicXML 4.0 partwise | `test_parse_minimal_score` | ☐ |
| Reject score-timewise with message | `test_reject_score_timewise` | ☐ |
| Round-trip fidelity | `test_round_trip_*` | ☐ |
| Parse all note variants | `test_parse_note_*` | ☐ |
| Parse multi-voice scores | `test_parse_two_voices` | ☐ |
| Parse repeat structures | `test_parse_repeats` | ☐ |
| Parse dynamics and directions | `test_parse_dynamics` | ☐ |
| Parse notations (slurs, ties) | `test_parse_notations` | ☐ |
| Parse lyrics | `test_parse_lyrics` | ☐ |
| Parse score header | `test_parse_full_header` | ☐ |

### Non-Functional Requirements

| Requirement | Metric | Status |
|-------------|--------|--------|
| Error messages include byte position | All ParseError variants | ☐ |
| Error messages are descriptive | Manual review | ☐ |
| Unknown elements skipped gracefully | No panics on unknown | ☐ |
| Memory efficient | No full DOM load | ☐ |
| Code is idiomatic Rust | Clippy clean | ☐ |
| Public API documented | `cargo doc` | ☐ |

### Compatibility

| Source | Test File | Parses | Round-trips |
|--------|-----------|--------|-------------|
| Hand-written | `twinkle.musicxml` | ☐ | ☐ |
| MuseScore 4 | `musescore_export.musicxml` | ☐ | ☐ |
| Finale | `finale_export.musicxml` | ☐ | ☐ |
| Sibelius | `sibelius_export.musicxml` | ☐ | ☐ |
| LilyPond | `lilypond_export.musicxml` | ☐ | ☐ |

---

## Final Validation Steps

### 1. Run All Tests

```bash
cargo test --all
```

All tests must pass.

### 2. Run Clippy

```bash
cargo clippy -- -D warnings
```

No warnings allowed.

### 3. Generate Documentation

```bash
cargo doc --open
```

Review `musicxml::parse` documentation.

### 4. Manual Validation

1. Create a test score in MuseScore
2. Export as MusicXML
3. Parse with Fermata: `let score = fermata::musicxml::parse(&xml)?`
4. Emit back: `let xml2 = fermata::musicxml::emit(&score)?`
5. Open `xml2` in MuseScore
6. Verify identical rendering

### 5. Update Bootstrap Document

Add to `0006-fermata-lisp-project-bootstrap-document.md`:

```markdown
## Phase 3: MusicXML Parser — COMPLETE

- `fermata::musicxml::parse(&xml)` converts MusicXML → IR
- Round-trip fidelity with Phase 2 emitter
- Comprehensive test coverage
- Compatible with MuseScore, Finale, Sibelius exports
```

---

## Handoff Notes

### Known Limitations

Document any known limitations:

- [ ] `score-timewise` not supported (intentional)
- [ ] Layout elements (`<defaults>`) stubbed (deferred)
- [ ] Some rarely-used elements may be skipped
- [ ] Non-traditional keys may have limited support

### Future Improvements

Potential enhancements for later:

- [ ] Lenient parsing mode with warnings
- [ ] Streaming parse for very large files
- [ ] Partial parse (specific parts/measures)
- [ ] Validation against XSD

### File Manifest

```
src/musicxml/
├── mod.rs           # Public API
├── emit.rs          # Phase 2: IR → XML
├── writer.rs        # Phase 2: XmlWriter helper
├── divisions.rs     # Phase 2: Duration calculations
├── parse.rs         # Phase 3: XML → IR
├── reader.rs        # Phase 3: XmlReader helper
└── values.rs        # Phase 3: String → enum parsers

tests/
├── emit_tests.rs    # Phase 2 tests
├── parse_tests.rs   # Phase 3 tests
├── round_trip.rs    # Combined tests
└── fixtures/
    ├── twinkle.musicxml
    ├── two_voices.musicxml
    ├── with_repeats.musicxml
    ├── with_dynamics.musicxml
    ├── with_lyrics.musicxml
    └── full_header.musicxml
```

---

## Sign-Off

**Phase 3 Complete When:**

- [ ] All milestone checklists complete
- [ ] All success criteria met
- [ ] All tests pass
- [ ] Documentation updated
- [ ] Bootstrap document updated
- [ ] Code reviewed and merged

---

*End of Phase 3 Documentation*

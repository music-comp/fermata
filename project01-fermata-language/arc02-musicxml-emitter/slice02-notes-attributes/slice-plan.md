# M2 · Attributes, notes and the Twinkle fixture

**Input** · M1

**Primary record** · V0007 · `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md`

**Change evidence** · 620d702 · [commit details](../../../artifacts/changes.md)

The same commit includes navigation.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 474–605. Historical instructions and check marks carry no current authority.

## Milestone 2: Core Note & Attributes (Tasks 2.1–2.5)

### Task 2.1: Implement Attributes Emission

The `<attributes>` element contains key, time, clef, divisions, etc.

**Element Order (per XSD):**

1. `<footnote>`, `<level>` (editorial)
2. `<divisions>`
3. `<key>`*
4. `<time>`*
5. `<staves>`
6. `<part-symbol>`
7. `<instruments>`
8. `<clef>`*
9. `<staff-details>`*
10. `<transpose>`*
11. `<for-part>`*
12. `<directive>`*
13. `<measure-style>`*

**Implementation approach:**

- Emit elements in strict XSD order
- Handle multiple keys/times/clefs (for different staves)
- Convert enums to lowercase strings for XML values

**Acceptance:** Test emits valid attributes with key (C major), time (4/4), clef (treble).

---

### Task 2.2: Implement Core Note Emission

The `<note>` element is the most complex. Focus on core structure first.

**Element Order (per XSD):**

1. Grace OR Cue OR Full-note content (chord, pitch/rest/unpitched)
2. Duration (for regular and cue notes)
3. Tie
4. `<instrument>`*
5. Editorial voice (`<footnote>`, `<level>`, `<voice>`)
6. `<type>`
7. `<dot>`*
8. `<accidental>`
9. `<time-modification>`
10. `<stem>`
11. `<notehead>`
12. `<notehead-text>`
13. `<staff>`
14. `<beam>`* (0-8)
15. `<notations>`*
16. `<lyric>`*
17. `<play>`
18. `<listen>`

**Key helper functions needed:**

- `note_type_value_to_string()` - converts enum to XML string
- `emit_full_note()` - handles chord flag + pitch/rest/unpitched
- `emit_pitch()` - step, alter, octave

**Acceptance:** Test emits valid note with pitch C4, quarter duration.

---

### Task 2.3: Implement Tie, Grace, Accidental, Time Modification

**Tie:** Empty element with `type="start|stop|continue"` attribute

**Grace:** Empty element with optional attributes:

- `slash="yes|no"`
- `steal-time-previous`, `steal-time-following` (percentages)
- `make-time` (divisions)

**Accidental:** Element with value content + attributes:

- Values: sharp, flat, natural, double-sharp, double-flat, etc.
- Attributes: cautionary, editorial, parentheses, bracket

**Time Modification:** For tuplets

- `<actual-notes>` (required)
- `<normal-notes>` (required)
- `<normal-type>` (optional)
- `<normal-dot>`* (optional, multiple)

**Acceptance:** Test ties, grace notes, accidentals, and triplets.

---

### Task 2.4: Implement Beam and Stem

**Beam:** Element with value content + attributes

- Values: begin, continue, end, forward hook, backward hook
- `number` attribute (1-8, beam level)
- `repeater`, `fan` attributes

**Stem:** Element with value content

- Values: up, down, none, double
- Position attributes optional

**Notehead:** Element with value content + attributes

- Values: slash, triangle, diamond, square, cross, x, circle-x, normal, none, etc.
- `filled`, `parentheses` attributes

**Acceptance:** Test beaming patterns for eighth notes.

---

### Task 2.5: Write "Twinkle Twinkle" Integration Test

Create a complete test that emits "Twinkle Twinkle Little Star" (first phrase) and validates:

1. Output is well-formed XML
2. Opens in MuseScore without errors

The test should:

- Build a `ScorePartwise` programmatically
- Call `emit()` and verify structure
- Write output to `target/twinkle.musicxml` for manual inspection

**Acceptance:** XML opens in MuseScore, displays correct notes.

---


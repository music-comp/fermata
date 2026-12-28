# M5 · Lyrics, ornaments, technical marks and score header

**Input** · M1–4

**Primary record** · V0007 · `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md`

**Change evidence** · a77028f 6cb481b · [commit details](../../../artifacts/changes.md)

Tests were added separately. External display checks remain unknown.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 763–843. Historical instructions and check marks carry no current authority.

## Milestone 5: Extended Features (Tasks 5.1–5.5)

### Task 5.1: Implement Lyrics

**Lyric:** Syllable attached to note

- `number` attribute (verse number)
- `name` attribute (part name)
- Children: syllabic?, text, elision*, extend?, end-line?, end-paragraph?

**Syllabic values:** single, begin, middle, end

**Extend:** Melisma line

**Acceptance:** Test lyric syllables with melisma.

---

### Task 5.2: Implement Ornaments

**Ornaments:** Container

- trill-mark, turn, delayed-turn, inverted-turn, shake, wavy-line
- mordent, inverted-mordent
- tremolo (with marks count)
- accidental-mark

**Acceptance:** Test trill marks and tremolos.

---

### Task 5.3: Implement Technical Marks

**Technical:** Container for instrument-specific marks

- up-bow, down-bow, harmonic, open-string, thumb-position
- fingering, pluck, string, fret
- hammer-on, pull-off, bend, tap
- heel, toe, fingernails

**Acceptance:** Test fingering and string numbers.

---

### Task 5.4: Implement Score Header Elements

Complete the score header (work, identification, defaults, credits):

**Work:** Work identification

- work-number, work-title, opus

**Identification:** Creator/rights metadata

- creator* (with type attribute: composer, lyricist, arranger, etc.)
- rights*
- encoding, source, relation

**Credit:** Title page text

**Acceptance:** Test score with title, composer, copyright.

---

### Task 5.5: Comprehensive Integration Test Suite

Create a test module with multiple real-world examples:

- Simple melody (single voice, basic attributes)
- Chord progression (multiple chord voicings)
- Piano grand staff (two staves, bass and treble)
- Tuplets and dots (triplets, dotted rhythms)
- Dynamics and articulations (full expression)
- Repeats and codas (navigation structure)
- Vocal with lyrics (syllables, melisma)
- Orchestral score (multiple parts, part groups)

**Acceptance:** All tests pass, output validated in MuseScore.

---


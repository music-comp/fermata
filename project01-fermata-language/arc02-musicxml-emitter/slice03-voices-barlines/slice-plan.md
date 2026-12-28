# M3 · Voice movement, repeats and voltas

**Input** · M1–2

**Primary record** · V0007 · `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md`

**Change evidence** · 620d702 · [commit details](../../../artifacts/changes.md)

No separate merge boundary for M3.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 606–671. Historical instructions and check marks carry no current authority.

## Milestone 3: Voice, Barlines, Navigation (Tasks 3.1–3.4)

### Task 3.1: Implement Backup and Forward

**Backup:** Moves time position backward for multiple voices

- `<duration>` (required)
- Editorial elements optional

**Forward:** Moves time position forward

- `<duration>` (required)
- Editorial-voice, staff optional

**Acceptance:** Test two-voice measure with backup.

---

### Task 3.2: Implement Barline

**Barline:** Container for bar styling and navigation

- `location` attribute: left, right, middle
- Children: bar-style, wavy-line, segno, coda, fermata, ending, repeat

**Bar-style values:** regular, dotted, dashed, heavy, light-light, light-heavy, heavy-light, heavy-heavy, tick, short, none

**Ending:** Volta brackets

- `number` attribute (required)
- `type` attribute: start, stop, discontinue

**Repeat:** Repeat signs

- `direction` attribute: forward, backward
- `times` attribute (optional)

**Acceptance:** Test repeat barlines and volta brackets.

---

### Task 3.3: Write Multi-Voice Test

Create a test case with two voices (soprano + alto):

- Voice 1: C4 half, D4 half
- Voice 2: E3 half, F3 half
- Uses backup to return to start of measure for voice 2

**Acceptance:** Two voices display correctly in MuseScore.

---

### Task 3.4: Write Repeat/Volta Test

Test repeat signs and first/second endings:

- Measure 1: start repeat
- Measure 2: first ending
- Measure 3: second ending
- Correct barline placement

**Acceptance:** Repeats and volta brackets display correctly.

---


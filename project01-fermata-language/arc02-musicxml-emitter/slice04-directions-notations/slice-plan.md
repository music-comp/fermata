# M4 · Dynamics, metronome, wedges and articulations

**Input** · Writer and note emission

**Primary record** · V0007 · `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md`

**Change evidence** · 6ad82a1 · [commit details](../../../artifacts/changes.md)

The later module split is a structural change.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 672–762. Historical instructions and check marks carry no current authority.

## Milestone 4: Directions and Notations (Tasks 4.1–4.6)

### Task 4.1: Implement Direction Container

**Direction:** Container for musical directions

- `placement` attribute: above, below
- `directive` attribute: yes/no
- Children: direction-type+, offset?, editorial-voice?, staff?, sound?

**Direction-type:** The actual direction content

- Many choices: rehearsal, segno, coda, words, dynamics, wedge, metronome, etc.

**Acceptance:** Compiles with direction structure.

---

### Task 4.2: Implement Dynamics

**Dynamics:** Container for dynamic markings

- Empty elements for standard dynamics: p, pp, ppp, f, ff, fff, mp, mf, sf, sfz, fp, etc.
- `<other-dynamics>` for text

**Acceptance:** Test dynamics markings display correctly.

---

### Task 4.3: Implement Wedge (Crescendo/Decrescendo)

**Wedge:** Hairpin dynamics

- `type` attribute: crescendo, diminuendo, stop, continue
- `number` attribute for multiple concurrent wedges
- `spread`, `niente`, `line-type` attributes

**Acceptance:** Test crescendo/decrescendo hairpins.

---

### Task 4.4: Implement Metronome

**Metronome:** Tempo markings

- `beat-unit` (note type)
- `beat-unit-dot`*
- `per-minute` (tempo value)
- Or complex patterns with `metronome-note`

**Acceptance:** Test tempo markings.

---

### Task 4.5: Implement Notations Container

**Notations:** Container for note-attached notations

- Children: tied, slur, tuplet, articulations, ornaments, technical, dynamics, fermata, arpeggiate, glissando, slide, etc.

**Tied:** Visual tie notation

- `type` attribute: start, stop, continue, let-ring
- `number`, `line-type`, bezier attributes

**Slur:** Slur/phrase marking

- `type` attribute: start, stop, continue
- `number` attribute (1-16)

**Acceptance:** Test tied notes and slurs.

---

### Task 4.6: Implement Articulations and Fermata

**Articulations:** Container

- accent, strong-accent, staccato, tenuto, detached-legato, staccatissimo, spiccato
- breath-mark, caesura
- scoop, plop, doit, falloff (jazz articulations)

**Fermata:** Pause/hold

- `type` attribute: upright, inverted
- Value: normal, angled, square, double-angled, double-square, double-dot, half-curve, curlew

**Acceptance:** Test staccato, accent, fermata markings.

---


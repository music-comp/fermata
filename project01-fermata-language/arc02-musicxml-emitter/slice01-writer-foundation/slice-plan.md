# M1 · XML writer, divisions and score skeleton

**Input** · IR

**Primary record** · V0007 · `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md`

**Change evidence** · 1462693 · [commit details](../../../artifacts/changes.md)

The skeleton precedes musical content.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 61–473. Historical instructions and check marks carry no current authority.

## Milestone 1: Foundation (Tasks 1.1–1.4)

### Task 1.1: Create Module Structure

Create the `musicxml` module scaffold:

```rust
// src/musicxml/mod.rs
mod emit;
mod writer;
mod divisions;

pub use emit::emit_score;

use crate::ir::ScorePartwise;

/// Emit a MusicXML document from a ScorePartwise IR.
/// Returns the complete XML string including declaration and DOCTYPE.
pub fn emit(score: &ScorePartwise) -> Result<String, EmitError> {
    emit::emit_score(score)
}

#[derive(Debug, Clone, PartialEq)]
pub enum EmitError {
    XmlWrite(String),
    InvalidData(String),
}

impl std::fmt::Display for EmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmitError::XmlWrite(msg) => write!(f, "XML write error: {}", msg),
            EmitError::InvalidData(msg) => write!(f, "Invalid IR data: {}", msg),
        }
    }
}

impl std::error::Error for EmitError {}
```

**Acceptance:** Module compiles, `emit()` is callable (can return placeholder).

---

### Task 1.2: Implement XmlWriter Helper

Create a wrapper that simplifies common patterns:

```rust
// src/musicxml/writer.rs
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use std::io::Cursor;

pub struct XmlWriter {
    writer: Writer<Cursor<Vec<u8>>>,
}

impl XmlWriter {
    pub fn new() -> Self {
        let writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
        Self { writer }
    }

    /// Write XML declaration and DOCTYPE
    pub fn write_header(&mut self) -> Result<(), quick_xml::Error> {
        // <?xml version="1.0" encoding="UTF-8"?>
        self.writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;

        // DOCTYPE for MusicXML 4.0 partwise
        self.writer.get_mut().get_mut().extend_from_slice(
            b"\n<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \"http://www.musicxml.org/dtds/partwise.dtd\">\n"
        );
        Ok(())
    }

    /// Start an element with no attributes
    pub fn start_element(&mut self, name: &str) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::Start(BytesStart::new(name)))
    }

    /// Write a start tag with attributes from builder
    pub fn write_start(&mut self, builder: ElementBuilder) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::Start(builder.into_bytes_start()))
    }

    /// End the current element
    pub fn end_element(&mut self, name: &str) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::End(BytesEnd::new(name)))
    }

    /// Write an empty element <name/>
    pub fn empty_element(&mut self, name: &str) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::Empty(BytesStart::new(name)))
    }

    /// Write an empty element with attributes
    pub fn empty_element_with_attrs(&mut self, builder: ElementBuilder) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::Empty(builder.into_bytes_start()))
    }

    /// Write a simple element: <name>text</name>
    pub fn text_element(&mut self, name: &str, text: &str) -> Result<(), quick_xml::Error> {
        self.start_element(name)?;
        self.writer.write_event(Event::Text(BytesText::new(text)))?;
        self.end_element(name)
    }

    /// Write element only if value is Some
    pub fn optional_text_element<T: std::fmt::Display>(
        &mut self,
        name: &str,
        value: &Option<T>,
    ) -> Result<(), quick_xml::Error> {
        if let Some(v) = value {
            self.text_element(name, &v.to_string())?;
        }
        Ok(())
    }

    /// Write raw text content (for use inside open elements)
    pub fn write_text(&mut self, text: &str) -> Result<(), quick_xml::Error> {
        self.writer.write_event(Event::Text(BytesText::new(text)))
    }

    /// Consume and return the XML string
    pub fn into_string(self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.writer.into_inner().into_inner())
    }
}

/// Builder for elements with attributes
pub struct ElementBuilder {
    start: BytesStart<'static>,
}

impl ElementBuilder {
    pub fn new(name: &str) -> Self {
        Self {
            start: BytesStart::new(name.to_string()),
        }
    }

    pub fn attr(mut self, key: &str, value: &str) -> Self {
        self.start.push_attribute((key, value));
        self
    }

    pub fn optional_attr<T: std::fmt::Display>(self, key: &str, value: &Option<T>) -> Self {
        match value {
            Some(v) => self.attr(key, &v.to_string()),
            None => self,
        }
    }

    pub fn into_bytes_start(self) -> BytesStart<'static> {
        self.start
    }
}
```

**Acceptance:** Unit tests pass for helper methods.

---

### Task 1.3: Implement Divisions Calculator

The `divisions` element defines how many units equal one quarter note. We need to compute the LCM of all duration denominators in a part.

```rust
// src/musicxml/divisions.rs
use crate::ir::{NoteTypeValue, TimeModification};

/// Standard divisions value that handles all common subdivisions.
/// 960 = LCM(1,2,3,4,5,6,7,8,9,10,12,15,16) — covers up to 16th note triplets and quintuplets
pub const STANDARD_DIVISIONS: u32 = 960;

/// Convert a note type to its duration in divisions (given divisions per quarter)
pub fn note_type_to_divisions(note_type: &NoteTypeValue, divisions: u32) -> u32 {
    match note_type {
        NoteTypeValue::Maxima => divisions * 32,
        NoteTypeValue::Long => divisions * 16,
        NoteTypeValue::Breve => divisions * 8,
        NoteTypeValue::Whole => divisions * 4,
        NoteTypeValue::Half => divisions * 2,
        NoteTypeValue::Quarter => divisions,
        NoteTypeValue::Eighth => divisions / 2,
        NoteTypeValue::N16th => divisions / 4,
        NoteTypeValue::N32nd => divisions / 8,
        NoteTypeValue::N64th => divisions / 16,
        NoteTypeValue::N128th => divisions / 32,
        NoteTypeValue::N256th => divisions / 64,
        NoteTypeValue::N512th => divisions / 128,
        NoteTypeValue::N1024th => divisions / 256,
    }
}

/// Apply dots to a base duration
/// Each dot adds half of the previous duration
pub fn apply_dots(base_duration: u32, num_dots: usize) -> u32 {
    let mut total = base_duration;
    let mut addition = base_duration;
    for _ in 0..num_dots {
        addition /= 2;
        total += addition;
    }
    total
}

/// Apply time modification (tuplet ratio) to a duration
pub fn apply_time_modification(duration: u32, time_mod: &TimeModification) -> u32 {
    // actual_notes in the time of normal_notes
    // e.g., 3:2 triplet means 3 notes in time of 2
    // So each note's duration = base_duration * normal / actual
    (duration * time_mod.normal_notes) / time_mod.actual_notes
}

/// Calculate duration for a note given divisions, type, dots, and time modification
pub fn calculate_duration(
    note_type: &NoteTypeValue,
    dots: usize,
    time_modification: Option<&TimeModification>,
    divisions: u32,
) -> u32 {
    let base = note_type_to_divisions(note_type, divisions);
    let dotted = apply_dots(base, dots);
    match time_modification {
        Some(tm) => apply_time_modification(dotted, tm),
        None => dotted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quarter_note() {
        assert_eq!(note_type_to_divisions(&NoteTypeValue::Quarter, 960), 960);
    }

    #[test]
    fn test_half_note() {
        assert_eq!(note_type_to_divisions(&NoteTypeValue::Half, 960), 1920);
    }

    #[test]
    fn test_eighth_note() {
        assert_eq!(note_type_to_divisions(&NoteTypeValue::Eighth, 960), 480);
    }

    #[test]
    fn test_dotted_quarter() {
        let base = note_type_to_divisions(&NoteTypeValue::Quarter, 960);
        assert_eq!(apply_dots(base, 1), 1440);
    }

    #[test]
    fn test_triplet_quarter() {
        let tm = TimeModification {
            actual_notes: 3,
            normal_notes: 2,
            normal_type: None,
            normal_dots: 0,
        };
        let base = note_type_to_divisions(&NoteTypeValue::Quarter, 960);
        assert_eq!(apply_time_modification(base, &tm), 640);
    }
}
```

**Acceptance:** Unit tests verify duration calculations.

---

### Task 1.4: Minimal Score Emission (Skeleton Only)

Implement the top-level structure emission:

```rust
// src/musicxml/emit.rs
use crate::ir::*;
use crate::musicxml::writer::{XmlWriter, ElementBuilder};
use crate::musicxml::EmitError;

pub fn emit_score(score: &ScorePartwise) -> Result<String, EmitError> {
    let mut w = XmlWriter::new();

    w.write_header().map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    // <score-partwise version="4.0">
    let mut root = ElementBuilder::new("score-partwise");
    if let Some(ref v) = score.version {
        root = root.attr("version", v);
    }
    w.write_start(root).map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    // Score header elements (work, identification, defaults, credits, part-list)
    emit_score_header(&mut w, score)?;

    // Parts
    for part in &score.parts {
        emit_part(&mut w, part)?;
    }

    w.end_element("score-partwise").map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    w.into_string().map_err(|e| EmitError::XmlWrite(e.to_string()))
}

fn emit_score_header(w: &mut XmlWriter, score: &ScorePartwise) -> Result<(), EmitError> {
    // TODO: work, movement-number, movement-title, identification, defaults, credits
    emit_part_list(w, &score.part_list)?;
    Ok(())
}

fn emit_part_list(w: &mut XmlWriter, part_list: &PartList) -> Result<(), EmitError> {
    w.start_element("part-list").map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    for element in &part_list.content {
        match element {
            PartListElement::ScorePart(sp) => emit_score_part(w, sp)?,
            PartListElement::PartGroup(pg) => emit_part_group(w, pg)?,
        }
    }

    w.end_element("part-list").map_err(|e| EmitError::XmlWrite(e.to_string()))?;
    Ok(())
}

fn emit_score_part(w: &mut XmlWriter, sp: &ScorePart) -> Result<(), EmitError> {
    let elem = ElementBuilder::new("score-part").attr("id", &sp.id);
    w.write_start(elem).map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    // part-name is required
    w.text_element("part-name", &sp.part_name.value)
        .map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    // TODO: part-name-display, part-abbreviation, group, score-instrument, midi-device, midi-instrument

    w.end_element("score-part").map_err(|e| EmitError::XmlWrite(e.to_string()))?;
    Ok(())
}

fn emit_part_group(w: &mut XmlWriter, _pg: &PartGroup) -> Result<(), EmitError> {
    // TODO: implement part-group emission
    Ok(())
}

fn emit_part(w: &mut XmlWriter, part: &Part) -> Result<(), EmitError> {
    let elem = ElementBuilder::new("part").attr("id", &part.id);
    w.write_start(elem).map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    for measure in &part.measures {
        emit_measure(w, measure)?;
    }

    w.end_element("part").map_err(|e| EmitError::XmlWrite(e.to_string()))?;
    Ok(())
}

fn emit_measure(w: &mut XmlWriter, measure: &Measure) -> Result<(), EmitError> {
    let elem = ElementBuilder::new("measure").attr("number", &measure.number);
    w.write_start(elem).map_err(|e| EmitError::XmlWrite(e.to_string()))?;

    for element in &measure.content {
        emit_music_data(w, element)?;
    }

    w.end_element("measure").map_err(|e| EmitError::XmlWrite(e.to_string()))?;
    Ok(())
}

fn emit_music_data(w: &mut XmlWriter, element: &MusicDataElement) -> Result<(), EmitError> {
    match element {
        MusicDataElement::Note(note) => emit_note(w, note),
        MusicDataElement::Backup(backup) => emit_backup(w, backup),
        MusicDataElement::Forward(forward) => emit_forward(w, forward),
        MusicDataElement::Direction(dir) => emit_direction(w, dir),
        MusicDataElement::Attributes(attrs) => emit_attributes(w, attrs),
        MusicDataElement::Harmony(harmony) => emit_harmony(w, harmony),
        MusicDataElement::FiguredBass(fb) => emit_figured_bass(w, fb),
        MusicDataElement::Print(print) => emit_print(w, print),
        MusicDataElement::Sound(sound) => emit_sound(w, sound),
        MusicDataElement::Listening(listening) => emit_listening(w, listening),
        MusicDataElement::Barline(barline) => emit_barline(w, barline),
        MusicDataElement::Grouping(grouping) => emit_grouping(w, grouping),
        MusicDataElement::Link(link) => emit_link(w, link),
        MusicDataElement::Bookmark(bookmark) => emit_bookmark(w, bookmark),
    }
}

// Stub implementations — to be completed in later tasks
fn emit_note(w: &mut XmlWriter, _note: &Note) -> Result<(), EmitError> { Ok(()) }
fn emit_backup(w: &mut XmlWriter, _backup: &Backup) -> Result<(), EmitError> { Ok(()) }
fn emit_forward(w: &mut XmlWriter, _forward: &Forward) -> Result<(), EmitError> { Ok(()) }
fn emit_direction(w: &mut XmlWriter, _dir: &Direction) -> Result<(), EmitError> { Ok(()) }
fn emit_attributes(w: &mut XmlWriter, _attrs: &Attributes) -> Result<(), EmitError> { Ok(()) }
fn emit_harmony(w: &mut XmlWriter, _harmony: &Harmony) -> Result<(), EmitError> { Ok(()) }
fn emit_figured_bass(w: &mut XmlWriter, _fb: &FiguredBass) -> Result<(), EmitError> { Ok(()) }
fn emit_print(w: &mut XmlWriter, _print: &Print) -> Result<(), EmitError> { Ok(()) }
fn emit_sound(w: &mut XmlWriter, _sound: &Sound) -> Result<(), EmitError> { Ok(()) }
fn emit_listening(w: &mut XmlWriter, _listening: &Listening) -> Result<(), EmitError> { Ok(()) }
fn emit_barline(w: &mut XmlWriter, _barline: &Barline) -> Result<(), EmitError> { Ok(()) }
fn emit_grouping(w: &mut XmlWriter, _grouping: &Grouping) -> Result<(), EmitError> { Ok(()) }
fn emit_link(w: &mut XmlWriter, _link: &Link) -> Result<(), EmitError> { Ok(()) }
fn emit_bookmark(w: &mut XmlWriter, _bookmark: &Bookmark) -> Result<(), EmitError> { Ok(()) }
```

**Acceptance:** Can emit an empty score with part-list skeleton.

---


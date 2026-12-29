# CC B refinement — concrete XML fields and boundary controls

Issued 2026.12.28, Project03 / Arc02 / Slice02, iteration 01; execute this correction of cc-prompt.md and return to CDC. Immutable reviewed candidate 9130c340ab3cd9ebc5610273d52ba12057b50cd9, with original timing/parser foundations. Parent separately authorized follow-up already committed as 67b9d56083108bf4c4048aa567b8cbaff81020af before this formal refinement packet; preserve that chronology and work, do not backdate. This prompt consolidates that authorized work and the specific remaining CDC findings below. No new full audit or iteration reset.

Required-full: this prompt, initial cc-prompt.md, current slice-plan/ledger and cdc-verification.md; inspect exact source at both named commits and current dirty inputs. Preserve assigned Luna B model/role, B-only source/index/target ownership, additive APIs, signatures, unknown-extension controls and all native/independent gates. Read complete required sections/recover truncation and record short source-cited readback in existing return. No source A edits, full-branch merges, remote actions or agents. Existing parent-authorized tests may proceed within this contract.

## B001 / FER-B-009 — correct XML grammar at existing modeled fields

CDC independently built 9130c34 and ran these actual public parse/emit witnesses:

```xml
<attributes><staff-details><staff-type>cue</staff-type><staff-lines>4</staff-lines></staff-details></attributes>
<attributes><measure-style><measure-repeat type="start" slashes="3">2</measure-repeat></measure-style></attributes>
<attributes><measure-style><beat-repeat type="start" slashes="3"/></measure-style></attributes>
```

First loses staff_type (None); second incorrectly stores text 2 as slashes=2 and loses attribute3; third loses slashes entirely. Source: parser/mod.rs parse_staff_details[_from_empty]/parse_measure_style and emitter/attributes.rs paired paths. Correct staff-type is an optional child, not an attribute: [W3C staff-details](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/staff-details/). Both repeat forms take slashes as an attribute; measure-repeat text means the number of measures, a different quantity: [W3C measure-repeat](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/measure-repeat/), [W3C beat-repeat](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/beat-repeat/).

Parse/emit correct staff-type child order and validate its values; preserve existing IR StaffType without a new public layout. Read/write slashes from XML attribute on Start and Empty forms. Do not map measure count text to slashes. Existing public MeasureRepeat model has no count field: use explicit contextual unsupported error for nonempty count that cannot be represented losslessly rather than silently losing/conflating it; keep valid empty supported forms. Reject other known unrepresentable repeat payloads contextually rather than interpreting child text as slashes. Unknown extensions retain their separate compatibility policy.

Tests derive independent expected fields and exact emitted XML location: staff_type Some(Cue), staff_lines Some(4), `<staff-type>cue</staff-type>` child; repeat slashes Some(3) and `slashes="3"` output. Positive parse→emit→parse alone is insufficient because matching wrong grammar can agree. For nonempty count2 assert meaningful unsupported error until representable policy exists. Validate direct IR emission independently and legal empty stop/start cases as supported by current domain.

Within the same originally required editorial field boundary, parser attributes and notations still explicitly skip footnote/level, while IR contains Editorial. Preserve populated known editorial fields or explicitly reject them in both XML parse/output; do not return success after discarding them. Add a nondefault footnote/level witness and an ordinary empty-editorial control. No broad new standard-conformance work required.

## B001/B002/B004 — preserve the authorized follow-up already in progress

Retain 67b9d56's exact malformed note/attribute/tail/entity and checked adapter controls, real source-position errors, valid grace and unknown-extension positives. Known ratio/divisions domain checks belong the parser as well as public arithmetic adapters: explicit zero divisions/zero actual or normal notes must reject, while omitted optional attributes are distinct. No user-input panic or arbitrary success default when a required supplied ratio is malformed.

Preserve populated staff-tuning line/step/alter/octave and reject missing required tuning fields, including empty `<staff-tuning/>`; do not silently skip compact form. Preserve supported measure-style fields with correct grammar above or contextual errors. Coordinate added positive schema-shaped fixtures with parent instead of relying on emitter-generated expected input.

The already authorized notation fixture under note/notations is:

```xml
<other-notation type="single" number="2" print-object="no" placement="above" default-x="3">Echo &amp; more</other-notation><technical><heel substitution="yes" placement="below"/><toe substitution="no" placement="above"/></technical>
```

Assert actual OtherNotation text `Echo & more`, type Single, number2, print-object No, placement Above and default-x3, plus both ordered Technical variants and substitution/placement fields; then independent XML round trip. Paired and empty heel/toe must have equivalent field handling; valid empty technical marks must not disappear. Preserve usual note and technical controls.

## B005 / FER-B-006 — explicit ownership of remaining printer metadata

Parent approved routing additional handwritten pretty-printer movement/name-display/group/MIDI metadata repair to Slice05 integration, with an independently failing fixture and green scratch candidate. You retain typed ToSexpr/conversion obligations in this slice and must identify exact fields still owned by parent in return; do not claim the handwritten printer complete at 9130c34. This is an explicit scoped deferral with re-entry at Slice05's actual candidate/review, not removal of the original root. Avoid overlapping parent printer edits while producing B correction.

## Checks and return

CDC independent 9130c34 suite passed 4,016 library, six conversion integration and60 doctests,18 ignored. Retain that at its actual revision. Rerun the focused corrected XML/boundary tests, full affected conversion suite and native applicable gates; report foreign baseline strict docs/all-target limitations honestly. Existing scalar false/unsigned/finite float and checked timing positives remain protected; do not reset or weaken them. Complete `/private/tmp/fermata-repair-B/return.md` with exact foundation/candidate hashes, each root/ledger disposition and actual commands/populations, including known deferred printer fields and coverage below95% pending composed slice.

Commit only named B-owned source/tests, with both attribution trailers and applicable verified Rust pattern IDs in refactoring commit. Return exact commit and falsifying controls to CDC and primary. Independent acceptance remains pending until actual delta and witnesses reviewed. Preserve initial/iteration history and earlier observations.

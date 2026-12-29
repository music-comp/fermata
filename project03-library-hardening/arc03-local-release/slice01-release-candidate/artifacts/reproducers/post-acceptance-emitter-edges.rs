//! Regression observer for the precise preexisting release-contract edges.
use fermata::ir::score::{Appearance, Bookmark, Credit, CreditContent, Defaults, Link, OtherAppearance};
use fermata::ir::{MusicDataElement, ScorePartwise};

fn observe(name: &str, score: &ScorePartwise, sentinel: &str) -> bool {
    match fermata::musicxml::emit(score) {
        Err(error) => { println!("{name}: explicit error: {error}"); true }
        Ok(xml) => {
            let preserved = xml.contains(sentinel);
            println!("{name}: preserved={preserved}");
            preserved
        }
    }
}
fn main() {
    let base = fermata::lang::compile("(score (part :piano (measure (note c4 :q))))").unwrap();
    let mut link = base.clone();
    link.credits.push(Credit { page: Some(1), content: vec![CreditContent::Link(Link {
        href: "https://example.invalid/credit-7".into(), r#type: Some("simple".into()),
        role: None, title: None, show: None, actuate: None, name: None, element: None, position: None,
    })] });
    let mut bookmark = base.clone();
    bookmark.credits.push(Credit { page: Some(1), content: vec![CreditContent::Bookmark(Bookmark {
        id: "bookmark-7".into(), name: Some("Section Seven".into()), element: None, position: None,
    })] });
    let mut appearance = base.clone();
    appearance.defaults = Some(Defaults { appearance: Some(Appearance {
        other_appearances: vec![OtherAppearance { r#type: "custom-style".into(), value: "engraving-mode-7".into() }],
        ..Default::default()
    }), ..Default::default() });
    let preserved = [observe("credit-link", &link, "https://example.invalid/credit-7"),
        observe("credit-bookmark", &bookmark, "bookmark-7"),
        observe("other-appearance", &appearance, "engraving-mode-7")];
    let wrap = |lyric: &str| format!("<score-partwise><part-list><score-part id=\"P1\"><part-name>Piano</part-name></score-part></part-list><part id=\"P1\"><measure number=\"1\"><note><rest/><duration>1</duration>{lyric}</note></measure></part></score-partwise>");
    for lyric in ["<lyric/>", "<lyric></lyric>", "<lyric number=\"4\" name=\"verse four\"/>"] {
        let parsed = fermata::musicxml::parse(&wrap(lyric)).unwrap();
        let MusicDataElement::Note(note) = &parsed.parts[0].measures[0].content[0] else { panic!("note") };
        println!("{lyric}: lyric_count={}, verse={:?}", note.lyrics.len(), note.lyrics.first().and_then(|l| l.name.as_deref()));
    }
    assert!(preserved.iter().all(|value| *value), "populated modeled value silently omitted");
}

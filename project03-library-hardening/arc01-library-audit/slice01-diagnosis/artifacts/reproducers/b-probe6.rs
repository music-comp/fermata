use fermata::{musicxml,sexpr::{ToSexpr,FromSexpr},ir::{MusicDataElement,Note}};
fn main(){
let xml=r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><type>quarter</type><notations><slur type="start" number="1"/></notations><lyric number="1"><text>la</text></lyric></note></measure></part></score-partwise>"#;
let sc=musicxml::parse(xml).unwrap();if let MusicDataElement::Note(n)=&sc.parts[0].measures[0].content[0] {
let rt=Note::from_sexpr(&n.to_sexpr()).unwrap();println!("before notations {} lyrics {}; after notations {} lyrics {}; equal {}",n.notations.len(),n.lyrics.len(),rt.notations.len(),rt.lyrics.len(),**n==rt);
}
}

fn main() {
 let s=r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><direction><direction-type><bracket type="start" line-end="up"/></direction-type></direction><note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><notations><glissando type="start">gliss.</glissando><slide type="start">slide</slide></notations></note></measure></part></score-partwise>"#;
 let score=fermata::musicxml::parse(s).unwrap();
 let xml=fermata::musicxml::emit(&score).unwrap();
 for tag in ["Glissando","Slide","Bracket"] {println!("{} IR={} XML={}",tag,format!("{score:?}").contains(tag),xml.contains(&format!("<{}",tag.to_lowercase())));}
}

use fermata::musicxml;
fn main(){
let base=r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><attributes><divisions>4</divisions><part-symbol>brace</part-symbol><staff-details><staff-lines>4</staff-lines></staff-details></attributes><note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><type>quarter</type></note></measure></part></score-partwise>"#;
let score=musicxml::parse(base).unwrap();println!("attr IR {:?}",score.parts[0].measures[0].content);println!("xml {}",musicxml::emit(&score).unwrap());
for s in [base.replace("<duration>4</duration>","<duration>1.5</duration>"),base.replace("<divisions>4</divisions>","<divisions>4.5</divisions>"),base.replace("<duration>4</duration>","")] {println!("variant {:?}",musicxml::parse(&s).map(|_|()));}
}

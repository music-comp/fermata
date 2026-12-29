use fermata::{musicxml,sexpr::{self,ToSexpr}};
fn main() {
 let s=r#"<score-partwise version="4.0"><work><work-title>Title</work-title></work><movement-title>Movement</movement-title><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><note dynamics="80" print-object="no"><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><instrument id="I1"/><type size="cue">quarter</type><dot/></note></measure></part></score-partwise>"#;
 let sc=musicxml::parse(s).unwrap(); println!("IR {:?}",sc.parts[0].measures[0].content); println!("XML {}",musicxml::emit(&sc).unwrap()); println!("sexpr {:?}",sc.to_sexpr()); println!("print {}",sexpr::print_score(&sc));
 let t="(a) aaaaaaaaaaaaaaaaaé";println!("trailing {:?}",std::panic::catch_unwind(||sexpr::parse(t)));
}

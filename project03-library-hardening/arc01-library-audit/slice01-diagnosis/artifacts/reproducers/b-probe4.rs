use fermata::{musicxml,sexpr::{self, Sexpr, ToSexpr, FromSexpr}, ir::{NoteTypeValue,TimeModification}};
fn main(){
let base=r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><type>quarter</type></note></measure></part></score-partwise>"#;
for (label,s) in [("valid",base.to_string()),("trailing",format!("{base}garbage")),("second-root",format!("{base}{base}")),("truncated",base[..base.len()-4].to_string()),("mismatch",base.replace("</score-partwise>","</wrong>")),("missing-root-end",base.replace("</score-partwise>",""))] {
 println!("{label} {:?}", musicxml::parse(&s).map(|v|v.parts.len()));
}
for value in ["a\"b\\c\n\r\t<&", "é", ""] {
 let s=Sexpr::String(value.into());let text=sexpr::print_sexpr(&s);println!("string {value:?} => {text:?} => {:?}",sexpr::parse(&text));
}
let input="(a) ".to_string()+&"a".repeat(19)+"é";
println!("trailing utf8 {:?}",std::panic::catch_unwind(||sexpr::parse(&input)));
println!("u64 max ast {:?}",u64::MAX.to_sexpr());
println!("nil text {:?}",sexpr::from_sexpr_str::<bool>("nil"));
println!("false direct {:?}",bool::from_sexpr(&false.to_sexpr()));
println!("1024th {}",musicxml::note_type_to_divisions(&NoteTypeValue::N1024th,960));
let tm=TimeModification{actual_notes:3,normal_notes:2,normal_type:None,normal_dots:0};
println!("triplet {}",musicxml::apply_time_modification(960,&tm));
}

use fermata::{musicxml, sexpr::{self,ToSexpr,FromSexpr,Sexpr}, ir::{Pitch,Step,NoteTypeValue,TimeModification}};
fn main(){
 for s in ["(a) aaaaaaaaaaaaaaaaaé", "#false", "(#true)", "(nil)", "(a)éééééééééa"] {
  println!("parse {s:?} {:?}",std::panic::catch_unwind(||sexpr::parse(s)));
 }
 for s in ["<score-partwise><part-list><score-part id=\"P&amp;lt;\"><part-name>A</part-name></score-part></part-list><part id=\"P&amp;lt;\"><measure number=\"1\"/></part></score-partwise>","<score-partwise><part-list/></score-partwise>trailing","<score-partwise><part-list><score-part id=\"P1\"><part-name>A</part-name></score-part></part-list><part id=\"P1\"><measure number=\"1\"><note><pitch><step>C</step><octave>4</octave></pitch><duration>0</duration><type>quarter</type></note></measure></part></score-partwise>"]{
  println!("xml {s:?} => {:?}",musicxml::parse(s).map(|v| (v.clone(),musicxml::emit(&v))));
 }
 let p=Pitch{step:Step::C,alter:Some(0.5),octave:4}; println!("pitch {:?}",Pitch::from_sexpr(&p.to_sexpr()));
 let tm=TimeModification{actual_notes:0,normal_notes:2,normal_type:None,normal_dots:0};
 println!("zero tuplet {:?}",std::panic::catch_unwind(||musicxml::apply_time_modification(960,&tm)));
 println!("true bool {:?}",bool::from_sexpr(&Sexpr::Nil));
}

use fermata::{parse,compile_to,Target,MeasureElement,PitchAlter};
use fermata::lang::ast::{ClefSpec,TimeSpec,KeySpec,PitchStep,Mode,FermataDuration,DurationBase};
fn main(){
 let mut s=parse("(score (part :piano (measure (note c4 :q))))").unwrap();
 if let MeasureElement::Note(n)=&mut s.parts[0].measures[0].content[0] {n.pitch.octave=255; n.staff=Some(65536); n.duration=FermataDuration{base:DurationBase::Quarter,dots:255};}
 let x=compile_to(&s,Target::MusicXml).unwrap();
 println!("octave255={} staff0={} dots={}",x.contains("<octave>255</octave>"),x.contains("<staff>0</staff>"),x.matches("<dot").count());
 let c=fermata::lang::attributes::compile_clef_spec(&ClefSpec::Custom{sign:'G',line:0,octave_change:None}).unwrap();
 println!("custom clef line {:?}",c.line);
 let t=fermata::lang::attributes::compile_time_spec(&TimeSpec::Simple{beats:0,beat_type:0}).unwrap();
 println!("zero time {:?}",t.content);
 let k=fermata::lang::attributes::compile_key_spec(&KeySpec{root:PitchStep::C,root_alter:Some(PitchAlter::QuarterSharp),mode:Mode::Major}).unwrap();
 println!("quarter sharp key {:?}",k.content);
 let err=fermata::parse("(score\n (part :piano\n (measure (note z4))))").unwrap_err();
 println!("semantic error {:?}",err);
}

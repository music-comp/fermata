use fermata::ir::duration::NoteTypeValue;
use fermata::lang::ast::{DurationBase,FermataDuration};
fn main(){
 let a=fermata::lang::defaults::duration_to_divisions(NoteTypeValue::N512th,0);
 let b=fermata::lang::duration::compile_duration_divisions(&FermataDuration{base:DurationBase::FiveTwelfth,dots:0});
 println!("512th defaults={a}, compiler={b}");
 let a=fermata::lang::defaults::key_to_fifths(fermata::PitchStep::C,None,"bogus");
 println!("unknown key mode defaults={a}");
}

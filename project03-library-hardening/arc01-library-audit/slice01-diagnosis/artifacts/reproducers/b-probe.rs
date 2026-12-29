use fermata::{musicxml, sexpr::{self, ToSexpr, FromSexpr, Sexpr, ConvertError}};
fn main() {
    for s in ["#true", "#t", "(#false)", "true", "nil", "\"\\n\"", "\"a\\nb\"", "(a) ééééééééééé"] {
        println!("parse {s:?}: {:?}", std::panic::catch_unwind(|| sexpr::parse(s)));
    }
    println!("u64 max {:?}", u64::MAX.to_sexpr());
    println!("u64 restored {:?}", u64::from_sexpr(&u64::MAX.to_sexpr()));
    println!("nil bool {:?}", bool::from_sexpr(&Sexpr::Nil));
    println!("unicode error {:?}", std::panic::catch_unwind(|| ConvertError::type_mismatch("integer", &Sexpr::String("éééééééééééé".into()))));
    let xml = r#"<score-partwise version="4.0"><work><work-title>A &amp; B &lt; C &#65;</work-title></work><movement-title>Movement</movement-title><part-list><score-part id="P1"><part-name>Piano &amp; Friends</part-name></score-part></part-list><part id="P1"><measure number="1"/></part></score-partwise>"#;
    match musicxml::parse(xml) {
        Ok(score) => {
            println!("parsed work {:?} movement {:?} partlist {:?} parts {:?}",score.work,score.movement_title,score.part_list,score.parts);
            println!("emit {:?}",musicxml::emit(&score));
            println!("to_sexpr {:?}",score.to_sexpr());
            println!("print_score {}",sexpr::print_score(&score));
        }
        Err(e) => println!("xml error {e:?}"),
    }
}

use fermata::{parse,compile_to,Target};
use fermata::lang::ast::{LyricSpec,Syllabic,MeasureElement,Ornament};
fn main() {
 let mut s=parse("(score (part :piano (measure (note c4 :q) (chord (c4 e4) :q))))").unwrap();
 if let MeasureElement::Note(n)=&mut s.parts[0].measures[0].content[0] {
  n.lyric=Some(LyricSpec{text:"héllo & world".into(),syllabic:Syllabic::Begin,verse:Some(2)});
 }
 if let MeasureElement::Chord(c)=&mut s.parts[0].measures[0].content[1] {c.ornaments.push(Ornament::Trill);}
 let ir=fermata::lang::compile_fermata_score(&s).unwrap();
 println!("{:#?}",ir.parts[0].measures[0].content);
 let xml=compile_to(&s,Target::MusicXml).unwrap();
 println!("lyric={} trill={}",xml.contains("<lyric"),xml.contains("<trill-mark"));
}

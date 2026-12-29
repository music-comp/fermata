use fermata::sexpr::{self,Sexpr,FromSexpr};
fn main(){
for f in [0.5, 1e20, -1e20] {
 let text=sexpr::print_sexpr(&Sexpr::Float(f)); let parsed=sexpr::parse(&text);
 println!("{f} => {text} => {parsed:?}");
}
println!("u64 normal {}",u64::from_sexpr(&Sexpr::Integer(42)).unwrap());
}

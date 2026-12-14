use std::{rc::Rc,thread};fn main(){let n=Rc::new(1);thread::spawn(move||println!("{n}"));}

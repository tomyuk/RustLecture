trait Sink{type Error;fn emit(&mut self)->Result<(),Self::Error>;}fn bad(_: &mut dyn Sink){} fn main(){}

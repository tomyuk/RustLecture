enum Level{Info,Warn,Error} fn label(x:Level)->u8{match x{Level::Info=>0}} fn main(){let _=label(Level::Warn);}

fn parse()->Result<u32,std::num::ParseIntError>{"x".parse()} fn bad()->u32{parse()?} fn main(){let _=bad();}

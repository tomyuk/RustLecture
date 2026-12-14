enum Check{Passed,Failed,NotRun} fn gate(c:Check)->bool{match c{Check::Passed=>true}} fn main(){let _=gate(Check::NotRun);}

enum State{Pending,Done} fn label(s:State)->&'static str{match s{State::Pending=>"pending"}} fn main(){let _=label(State::Done);}

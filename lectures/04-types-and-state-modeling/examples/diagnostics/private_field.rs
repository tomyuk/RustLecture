// 期待する診断: error[E0603]（tuple struct constructor `Port` is private）
// Port の中身は非公開なので、モジュールの外からは Port(0) と直接作れない。
// 作る道はスマートコンストラクタ Port::new だけで、そこで範囲を検査している。
// 直し方: Port::new(8080) を使い、返ってくる Option を扱う。
mod config {
    #[derive(Debug)]
    pub struct Port(u16);

    impl Port {
        pub fn new(value: u16) -> Option<Port> {
            if value == 0 { None } else { Some(Port(value)) }
        }
    }
}

fn main() {
    let port = config::Port(0);
    println!("{port:?} {:?}", config::Port::new(80));
}

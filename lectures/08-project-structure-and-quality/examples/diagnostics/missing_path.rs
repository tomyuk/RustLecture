// 期待する診断: error[E0425]（cannot find function `read` in this scope）
// 兄弟モジュールの関数は、名前だけでは呼べない。パスで書くか、use で取り込む。
// 直し方: crate::input::read(..) と書く、または use crate::input::read; を足す。
mod input {
    pub fn read(path: &str) -> String {
        format!("<{path}>")
    }
}

mod engine {
    pub fn run(path: &str) -> usize {
        read(path).len()
    }
}

fn main() {
    println!("{}", engine::run("sample.log"));
}

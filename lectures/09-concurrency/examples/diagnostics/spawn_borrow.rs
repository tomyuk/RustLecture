// 期待する診断: error[E0373]（closure may outlive the current function）
// thread::spawn のクロージャは 'static を要求する。main より長く生きるかもしれない
// スレッドに、main のローカル変数 lines への参照を持たせることはできない。
// 直し方: move で所有権を渡す、または thread::scope を使う。
use std::thread;

fn main() {
    let lines = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    let handle = thread::spawn(|| lines.len());
    println!("{}", handle.join().unwrap());
}

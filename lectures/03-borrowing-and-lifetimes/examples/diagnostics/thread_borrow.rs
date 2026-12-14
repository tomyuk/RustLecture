// 借用したまま別スレッドへ渡そうとする。第9回で thread::scope を使って解決する。
// 期待する診断：error[E0373]: closure may outlive the current function, but it borrows `line`
use std::thread;

fn main() {
    let line = String::from("INFO|起動");
    let handle = thread::spawn(|| line.len()); // spawn したスレッドは main より長く動き得る
    println!("{}", handle.join().unwrap());
}

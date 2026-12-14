// 期待する診断: error[E0382]（use of moved value: `paths`）
// 一つ目の move クロージャが paths の所有権を持って行ったので、二つ目には渡せない。
// 直し方: 共有したいなら Arc<Vec<_>> を作って Arc::clone を渡す。
// 分けたいなら、スレッドごとに別の値（paths[0].clone() など）を渡す。
use std::thread;

fn main() {
    let paths = vec!["a.log".to_string(), "b.log".to_string()];
    let first = thread::spawn(move || paths.len());
    let second = thread::spawn(move || paths.len());
    println!("{} {}", first.join().unwrap(), second.join().unwrap());
}

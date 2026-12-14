// 期待する診断: error[E0373]（async block may outlive the current function, but it borrows `lines`）
// 'static を要求する関数（tokio::spawn など）に渡す Future は、ローカル変数を借用できない。
// spawn した処理は、呼び出し元の関数が終わった後も動き続けるかもしれないから。
// 直し方: async move { .. } で所有権を渡す。共有したいなら Arc で包んで clone を渡す。
use std::future::Future;

fn spawn_like<F: Future + Send + 'static>(future: F) {
    drop(future);
}

fn main() {
    let lines = vec![String::from("INFO|a"), String::from("ERROR|b")];
    spawn_like(async {
        println!("{}", lines.len());
    });
}

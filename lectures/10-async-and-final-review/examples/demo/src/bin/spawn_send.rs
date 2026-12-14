//! 第6節：tokio::spawn は Send + 'static を要求する。spawn_local なら Rc も使える。
use std::rc::Rc;
use std::sync::Arc;

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");

    // Arc は Send なので、spawn したタスクへ渡せる。async move で所有権ごと渡す。
    let shared = Arc::new(vec![1, 2, 3]);
    let total = runtime.block_on(async {
        let data = Arc::clone(&shared);
        let handle = tokio::spawn(async move { data.iter().sum::<i32>() });
        handle.await.expect("task does not panic")
    });
    println!("spawn + Arc: {total}");

    // Rc は Send ではない。tokio::spawn には渡せない（コンパイルエラー）。
    // LocalSet の上で spawn_local を使えば、同じスレッドの中だけで動くタスクとして起動できる。
    let local = tokio::task::LocalSet::new();
    let count = local.block_on(&runtime, async {
        let data = Rc::new(vec![1, 2, 3, 4]);
        let task_data = Rc::clone(&data);
        let handle = tokio::task::spawn_local(async move { task_data.len() });
        handle.await.expect("local task does not panic") + Rc::strong_count(&data)
    });
    println!("spawn_local + Rc: {count}");
}

//! 第3節：アダプタは遅延評価。消費するメソッドを呼ぶまで、何も動かない。
use lecture07_demo::*;

fn main() {
    // 配列でもスライスでも Vec でも、iter() の使い方は同じ。
    let records = [
        Record::new(Level::Info, "起動".into()),
        Record::new(Level::Error, "失敗".into()),
        Record::new(Level::Error, "再試行".into()),
    ];

    // ここではまだ何も表示されない。map と filter は「処理の予定」を作るだけ。
    let pipeline = records
        .iter()
        .inspect(|r| println!("  読む: {}", r.message))
        .filter(|r| r.is_error())
        .map(|r| r.message.len());
    println!("予定を作った");

    // 消費するメソッド（ここでは collect）を呼んで初めて動く。take(1) なので、一件見つかったら止まる。
    // 要素は一つずつ、全段を通り抜けてから次の要素へ進む。
    let first: Vec<usize> = pipeline.take(1).collect();
    println!("first={first:?}（3件目は読まれていない）");

    // 位置関係の処理：enumerate・zip・windows。
    for (i, r) in records.iter().enumerate().skip(1) {
        println!("{i}: {}", r.message);
    }
    let changed = records
        .windows(2)
        .filter(|w| w[0].level != w[1].level)
        .count();
    println!("level changes={changed}");
}

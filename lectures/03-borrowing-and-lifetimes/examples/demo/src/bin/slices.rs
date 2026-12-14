//! &str と &[T] で受け取ると、呼び出し側の選択肢が広がる。
//! 実行: cargo run --locked --bin slices

/// 文字列を読むだけの関数は &str を受け取る。
/// String・文字列リテラル・部分文字列のどれでも渡せる。
fn count_bars(text: &str) -> usize {
    text.matches('|').count()
}

/// 数値列を読むだけの関数は &[i32] を受け取る。
/// 配列・Vec・その一部のどれでも渡せる。
fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let owned = String::from("INFO|a|b");
    println!("{}", count_bars(&owned)); // &String は &str へ自動で変換される（参照外し型強制）
    println!("{}", count_bars("WARN|c")); // リテラルはもともと &'static str
    println!("{}", count_bars(&owned[5..])); // 部分文字列も &str

    let array = [1, 2, 3];
    let vector = vec![10, 20, 30, 40];
    println!("{}", total(&array));
    println!("{}", total(&vector)); // &Vec<i32> も &[i32] として渡せる
    println!("{}", total(&vector[1..3])); // 一部だけを借りる。複製はしない

    // len はバイト数。日本語の一文字は UTF-8 で 3 バイトのことが多い。
    let text = "記録";
    println!("bytes={} chars={}", text.len(), text.chars().count());
    // バイト位置で切るときは get を使うと、文字の途中なら None が返る。
    println!("{:?} {:?}", text.get(..1), text.get(..3));
    // 文字単位で位置を知りたいときは char_indices を使う。
    for (byte_index, ch) in text.char_indices() {
        println!("{byte_index}: {ch}");
    }
}

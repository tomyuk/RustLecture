//! 第6節：条件付きコンパイル。cfg は「コンパイルするかどうか」を決める。
//!
//! cargo run --bin features
//! cargo run --bin features --features verbose
//! cargo run --bin features --release

// feature "verbose" が有効なときだけ、この関数がコンパイルされる。
#[cfg(feature = "verbose")]
fn detail() -> &'static str {
    "verbose: 詳細を表示する"
}

#[cfg(not(feature = "verbose"))]
fn detail() -> &'static str {
    "verbose: 無効（--features verbose で有効）"
}

fn main() {
    println!("{}", detail());
    // cfg! は bool を返すマクロ。両方の分岐がコンパイルされ、値で選ぶ。
    println!(
        "debug_assertions: {}（--release では false）",
        cfg!(debug_assertions)
    );
    println!("target_os: {}", std::env::consts::OS);
    // CARGO_PKG_* は Cargo がコンパイル時に渡す環境変数。
    println!(
        "{} {} (rust-version {})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_RUST_VERSION")
    );
}

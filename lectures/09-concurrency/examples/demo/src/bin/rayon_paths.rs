//! 第8節：同じ処理を、順次・thread::scope・rayon の三通りで動かし、結果が一致することを確かめる。
//!
//! cargo run --bin rayon_paths
use std::path::PathBuf;

use logsum::app::merge;
use logsum::batch::{load_rayon, load_scoped};
use logsum::parse::{Policy, load};
use logsum::summary::Summary;

fn main() {
    // 講座の共通データ。CARGO_MANIFEST_DIR からたどるので、どこから実行しても同じファイルを読む。
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../shared/data");
    let paths = vec![
        data.join("sample.log"),
        data.join("invalid.log"),
        data.join("sample.log"),
    ];

    // 順次版：iter の map と collect。最初の失敗で止まる。
    let sequential: Result<Vec<_>, _> = paths.iter().map(|p| load(p, Policy::Skip)).collect();
    let scoped = load_scoped(&paths, Policy::Skip);
    let rayon = load_rayon(&paths, Policy::Skip);

    for (name, result) in [
        ("sequential", sequential),
        ("scoped", scoped),
        ("rayon", rayon),
    ] {
        // merge は Vec<Parsed> の所有権を受け取る。三つとも入力順を保つので、合算結果も一致する。
        let summary = Summary::from_parsed(&merge(result.expect("データは読める")));
        println!("{name:>10}: {summary}");
    }
    // rayon のプールの大きさ。既定では論理CPU数（環境変数 RAYON_NUM_THREADS で変えられる）。
    println!("rayon threads: {}", rayon::current_num_threads());
}

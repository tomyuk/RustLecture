//! 第8節：logsum の `cli::Args` を、実際のコマンドラインを使わずに解析してみる。
//!
//! `try_parse_from` は `parse` と違い、失敗してもプロセスを終了せず `Err` を返す。
//! テストで引数の解釈を確かめるときに使う形。

use clap::Parser;
use logsum::cli::{Args, Format};

fn main() {
    // 先頭の要素はプログラム名として扱われる（std::env::args と同じ並び）。
    let args = Args::try_parse_from(["logsum", "app.log", "--skip", "--format", "json"])
        .expect("正しい引数なので解析できる");
    println!("paths={:?} skip={} top={}", args.paths, args.skip, args.top);
    assert_eq!(args.format, Format::Json);

    // 必須の paths がない：clap::Error の kind で理由を判別できる。
    let missing = Args::try_parse_from(["logsum"]).unwrap_err();
    println!("paths なし: {:?}", missing.kind());

    // value_enum に無い値：使える値の一覧つきのエラーになる。
    let wrong = Args::try_parse_from(["logsum", "a.log", "--min-level", "debug"]).unwrap_err();
    println!("--min-level debug: {:?}", wrong.kind());
    // 終了コードは clap が決める。使い方の誤りは 2。
    println!("exit code: {}", wrong.exit_code());
}

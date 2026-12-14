//! 参照を保持する構造体と、所有する構造体を比べる。
//! 実行: cargo run --locked --bin record_view

/// 入力テキストの一部を借りて保持する。'a は「この値は入力より長く生きられない」という印。
#[derive(Debug)]
struct RecordView<'a> {
    level: &'a str,
    message: &'a str,
}

/// 入力から内容を複製して保持する。入力を捨てた後も使える。
struct OwnedRecord {
    level: String,
    message: String,
}

/// 戻り値の Vec の各要素は text の一部を指す。省略規則により寿命注釈は書かなくてよい。
fn parse_views(text: &str) -> Vec<RecordView<'_>> {
    text.lines()
        .filter_map(|line| line.split_once('|'))
        .map(|(level, message)| RecordView { level, message })
        .collect()
}

fn to_owned(view: &RecordView<'_>) -> OwnedRecord {
    OwnedRecord {
        level: view.level.to_owned(), // ここで初めて文字列を複製する
        message: view.message.to_owned(),
    }
}

fn main() {
    let kept: Vec<OwnedRecord>;
    {
        let text = String::from("INFO|起動\nWARN|再試行\nERROR|停止");
        let views = parse_views(&text); // text を借りるだけ。複製は 0 回
        for view in &views {
            println!("{} {}", view.level, view.message);
        }
        // ERROR だけを外へ持ち出したい。views は text より長く生きられないので複製する。
        kept = views
            .iter()
            .filter(|v| v.level == "ERROR")
            .map(to_owned)
            .collect();
    } // text と views はここで破棄される
    for record in &kept {
        println!("kept: {} {}", record.level, record.message);
    }
}

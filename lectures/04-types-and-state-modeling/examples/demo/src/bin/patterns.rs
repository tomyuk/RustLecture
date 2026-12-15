//! 第7節：match 以外のパターンの書き方。if let、let-else、matches!、let チェーン。
//! logsum の `RunState` を例に使う。
use logsum::model::*;

/// 完了したときの件数。完了していなければ None。
fn accepted_count(state: &RunState) -> Option<usize> {
    match state {
        RunState::Finished { accepted, .. } => Some(*accepted),
        // 「完了したかどうか」だけを問う関数なので、残りを _ でまとめてよい。
        _ => None,
    }
}

fn describe(state: &RunState) -> String {
    // if let：一つの形だけを取り出したいとき。
    if let RunState::Failed { line, reason } = state {
        return format!("失敗: {line}行目 {reason}");
    }
    // let-else：形が合わなければ早く抜け、合えば以降で変数を使う。
    let Some(count) = accepted_count(state) else {
        return format!("未完了 ({})", state.label());
    };
    format!("完了: {count}件")
}

fn main() {
    let states = [
        RunState::Pending,
        RunState::Pending.finish(),
        RunState::Pending.fail(3, "入力不正"),
        RunState::Pending
            .accept()
            .accept()
            .reject()
            .accept()
            .finish(),
    ];
    for s in &states {
        println!("{}", describe(s));
    }

    // matches!：形が合うかだけを bool で知りたいとき。ガード（if）も書ける。
    let finished = states
        .iter()
        .filter(|s| matches!(s, RunState::Finished { accepted, .. } if *accepted > 0))
        .count();
    println!("1件以上で完了: {finished}");

    // let チェーン（edition 2024）：if let と条件を && でつなぐ。
    for s in &states {
        if let RunState::Finished { accepted, rejected } = s
            && *accepted == 0
            && *rejected == 0
        {
            println!("0件で完了した処理がある");
        }
    }
}

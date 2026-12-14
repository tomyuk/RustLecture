//! 第7節：match 以外のパターンの書き方。if let、let-else、matches!、let チェーン。
use lecture04_demo::*;

fn describe(state: &JobState) -> String {
    // if let：一つの形だけを取り出したいとき。
    if let JobState::Failed { reason } = state {
        return format!("失敗: {reason}");
    }
    // let-else：形が合わなければ早く抜け、合えば以降で変数を使う。
    let Some(count) = completed_count(state) else {
        return format!("未完了 ({})", state_label(state));
    };
    format!("完了: {count}件")
}

fn main() {
    let states = [
        JobState::Pending,
        JobState::Done { count: 0 },
        JobState::Failed {
            reason: "入力不正".into(),
        },
        JobState::Done { count: 3 },
    ];
    for s in &states {
        println!("{}", describe(s));
    }

    // matches!：形が合うかだけを bool で知りたいとき。ガード（if）も書ける。
    let finished = states
        .iter()
        .filter(|s| matches!(s, JobState::Done { count } if *count > 0))
        .count();
    println!("1件以上で完了: {finished}");

    // let チェーン（edition 2024）：if let と条件を && でつなぐ。
    for s in &states {
        if let JobState::Done { count } = s
            && *count == 0
        {
            println!("0件で完了したジョブがある");
        }
    }
}

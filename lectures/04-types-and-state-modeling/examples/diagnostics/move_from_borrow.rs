// 期待する診断: error[E0507]（cannot move out of `state.reason` ... behind a shared reference）
// state は &JobState（借用）。パターンで reason を束縛すると String を移動しようとするが、
// 借りているだけのデータから所有権は取り出せない。
// 直し方: 戻り値を &str にして match state { JobState::Failed { reason } => reason, ... }
// （参照に対する match なので reason は &String になる）。所有値が要るなら reason.clone()。
enum JobState {
    Pending,
    Failed { reason: String },
}

fn reason_of(state: &JobState) -> String {
    match *state {
        JobState::Failed { reason } => reason,
        JobState::Pending => String::new(),
    }
}

fn main() {
    let state = JobState::Failed {
        reason: "入力不正".into(),
    };
    println!("{}", reason_of(&state));
    let _ = JobState::Pending;
}

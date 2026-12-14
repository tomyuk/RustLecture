// 期待する診断: error[E0004]（non-exhaustive patterns: `State::Done` not covered）
// match は enum のすべての値を扱わなければならない。Done の腕がない。
// 直し方: State::Done => "done" を足す。
// _ => ... でまとめると通るが、後で状態を足したときにここが検出されなくなる。
enum State {
    Pending,
    Done,
}

fn label(s: State) -> &'static str {
    match s {
        State::Pending => "pending",
    }
}

fn main() {
    let _ = label(State::Done);
}

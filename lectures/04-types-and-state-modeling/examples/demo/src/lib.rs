//! 第4回の題材：ログの一行と、集計ジョブの状態を型で表す。
//!
//! 状態ごとに持つデータが違うので、フラグと任意のフィールドの組ではなく、
//! データ付きの enum で表す。「完了していないのに件数がある」状態は、作ること自体ができない。

/// ログの重要度。
///
/// derive の意味：`Debug` は `{:?}` で表示、`Clone`/`Copy` は代入で複製、
/// `PartialEq`/`Eq` は `==`、`Hash` は `HashMap` のキー、`PartialOrd`/`Ord` は宣言順での比較。
/// 値を持たない列挙なので、すべて derive できる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// ログの一行。`message` が `String` を持つので `Copy` にはできない（`Clone` は明示的な複製）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}

impl Record {
    /// 関連関数（`self` を取らない）。`Record::new(..)` と型の名前で呼ぶ。
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }

    /// メソッド（`&self` を取る）。`record.is_error()` と値から呼ぶ。読むだけなので `&self`。
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

/// 集計ジョブの状態。状態ごとに、その状態でだけ意味のあるデータを持つ。
///
/// `Clone` を付けていないのは、状態を複製する必要がない設計だから。
/// `PartialEq` はテストの `assert_eq!` で比較するために付けている。
#[derive(Debug, PartialEq, Eq)]
pub enum JobState {
    /// まだ始まっていない。データなし。
    Pending,
    /// 実行中。データなし。
    Running,
    /// 完了。件数を持つ。0件も正常な完了。
    Done { count: usize },
    /// 失敗。理由を持つ。
    Failed { reason: String },
}

/// 表示用の短い名前。`&'static str` を返すのは、文字列リテラルを返すだけで複製が要らないから。
pub fn state_label(state: &JobState) -> &'static str {
    // すべての値を明示的に並べる。状態を足すと、ここがコンパイルエラーで知らせてくれる。
    // { .. } はフィールドを無視するパターン。
    match state {
        JobState::Pending => "pending",
        JobState::Running => "running",
        JobState::Done { .. } => "done",
        JobState::Failed { .. } => "failed",
    }
}

/// 完了した件数。完了していなければ `None`。
///
/// 「未完了」を 0 や -1 で表すと、「0件で完了」と区別できない。`Option` なら区別が型に残る。
pub fn completed_count(state: &JobState) -> Option<usize> {
    match state {
        // state は &JobState なので、count は &usize に束縛される。*count で値を複製して返す。
        JobState::Done { count } => Some(*count),
        // Done 以外はまとめて None。ここは「Done かどうか」だけを問う関数なので _ でよい。
        _ => None,
    }
}

/// レコードを数え終えた状態を作る。入力は借りるだけ。
pub fn finish(records: &[Record]) -> JobState {
    JobState::Done {
        count: records.len(),
    }
}

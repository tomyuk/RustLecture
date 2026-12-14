//! データの型。どのモジュールからも使われるので、ほかのモジュールに依存しない。

/// ログの重要度。宣言順（Info < Warn < Error）で比較できる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// 通常の情報。
    Info,
    /// 注意が必要。
    Warn,
    /// 失敗。
    Error,
}

/// ログの一行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// 重要度。
    pub level: Level,
    /// `|` より後ろの本文。
    pub message: String,
}

impl Record {
    /// 重要度と本文から作る。
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }

    /// 重要度が `Error` なら `true`。
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

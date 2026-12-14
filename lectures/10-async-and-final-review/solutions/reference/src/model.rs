//! ログの1件と、処理全体の状態を型で表す。

use crate::line::LineView;

/// ログのレベル。並び順は重要度の低い順で、`Ord` の比較にもこの順が使われる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// 通常の情報。
    Info,
    /// 注意。処理は続いている。
    Warn,
    /// 失敗。
    Error,
}

impl Level {
    /// `"INFO"`・`"warn"` のような表記からレベルを得る。大文字小文字は区別しない。
    ///
    /// 知らない表記には `None` を返す。理由まで伝える版は第5回で `Result` を使って作る。
    pub fn from_label(label: &str) -> Option<Self> {
        // eq_ignore_ascii_case は新しい String を作らずに比較できる。
        [Self::Info, Self::Warn, Self::Error]
            .into_iter()
            .find(|level| level.label().eq_ignore_ascii_case(label))
    }

    /// 出力に使う大文字の表記。どの値も文字列リテラルなので `&'static str` を返せる。
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

/// ログの1件。`message` を `String` で所有するので、元の本文を捨てたあとも使える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// レベル。
    pub level: Level,
    /// メッセージ本文。
    pub message: String,
}

impl Record {
    /// 値から直接作る。テストや例で使う。メッセージは `&str` でも `String` でも渡せる。
    pub fn new(level: Level, message: impl Into<String>) -> Self {
        Self {
            level,
            message: message.into(),
        }
    }

    /// ERROR の記録かどうか。
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }

    /// 借用の `LineView` から、所有する `Record` を作る。レベルが不明なら `None`。
    ///
    /// ここで初めて `to_string` で文字列を複製する。複製する場所を一か所に集めておくと、
    /// どこでメモリを確保しているかを追いやすい。
    pub fn from_view(view: &LineView<'_>) -> Option<Self> {
        let level = Level::from_label(view.level)?;
        Some(Self {
            level,
            message: view.message.to_string(),
        })
    }
}

/// 一回の処理の進み具合。
///
/// 「完了したのに失敗理由がある」「処理中なのに件数がない」といった組み合わせは、
/// 列挙子ごとに持つデータを分けることで、そもそも作れなくしている。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    /// まだ一行も読んでいない。
    Pending,
    /// 読み込み中。受け付けた件数と、受け付けなかった件数を持つ。
    Running {
        /// 受け付けた件数。
        accepted: usize,
        /// 受け付けなかった件数。
        rejected: usize,
    },
    /// 正常に終わった。
    Finished {
        /// 受け付けた件数。
        accepted: usize,
        /// 受け付けなかった件数。
        rejected: usize,
    },
    /// 途中で止まった。止まった行番号（1始まり）と理由を持つ。
    Failed {
        /// 止まった行番号。
        line: usize,
        /// 理由。
        reason: String,
    },
}

impl RunState {
    /// 1件受け付けたあとの状態を返す。`self` を消費して新しい状態を返す。
    ///
    /// `Finished` や `Failed` のあとに呼んでも状態は変わらない。終わった処理は再開しない。
    pub fn accept(self) -> Self {
        match self {
            Self::Pending => Self::Running {
                accepted: 1,
                rejected: 0,
            },
            Self::Running { accepted, rejected } => Self::Running {
                accepted: accepted + 1,
                rejected,
            },
            done => done,
        }
    }

    /// 1件受け付けなかったあとの状態を返す。
    pub fn reject(self) -> Self {
        match self {
            Self::Pending => Self::Running {
                accepted: 0,
                rejected: 1,
            },
            Self::Running { accepted, rejected } => Self::Running {
                accepted,
                rejected: rejected + 1,
            },
            done => done,
        }
    }

    /// 処理を終える。`Pending` のまま終えた場合は0件の完了とする。
    pub fn finish(self) -> Self {
        match self {
            Self::Pending => Self::Finished {
                accepted: 0,
                rejected: 0,
            },
            Self::Running { accepted, rejected } => Self::Finished { accepted, rejected },
            done => done,
        }
    }

    /// 処理を失敗として止める。すでに終わっていれば元の状態のまま。
    pub fn fail(self, line: usize, reason: impl Into<String>) -> Self {
        match self {
            Self::Pending | Self::Running { .. } => Self::Failed {
                line,
                reason: reason.into(),
            },
            done => done,
        }
    }

    /// 表示用の短いラベル。
    pub fn label(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running { .. } => "running",
            Self::Finished { .. } => "finished",
            Self::Failed { .. } => "failed",
        }
    }
}

/// 本文全体を読み、受け付けた `Record` と最終状態を返す。
///
/// 第4回の段階では、読めない行は数えて読み飛ばす。止めるか続けるかを選べるようにするのは第5回。
pub fn read_records(text: &str) -> (Vec<Record>, RunState) {
    let mut records = Vec::new();
    let mut state = RunState::Pending;
    for line in crate::line::content_lines(text) {
        match crate::line::split_line(line).and_then(|view| Record::from_view(&view)) {
            Some(record) => {
                records.push(record);
                state = state.accept();
            }
            None => state = state.reject(),
        }
    }
    (records, state.finish())
}

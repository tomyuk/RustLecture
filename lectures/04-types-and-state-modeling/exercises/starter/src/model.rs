//! ログの1件と、処理全体の状態を型で表す。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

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
        todo!("第4回: from_label を実装する")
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
        todo!("第4回: from_view を実装する")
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
        todo!("第4回: accept を実装する")
    }

    /// 1件受け付けなかったあとの状態を返す。
    pub fn reject(self) -> Self {
        todo!("第4回: reject を実装する")
    }

    /// 処理を終える。`Pending` のまま終えた場合は0件の完了とする。
    pub fn finish(self) -> Self {
        todo!("第4回: finish を実装する")
    }

    /// 処理を失敗として止める。すでに終わっていれば元の状態のまま。
    pub fn fail(self, line: usize, reason: impl Into<String>) -> Self {
        todo!("第4回: fail を実装する")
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
    todo!("第4回: read_records を実装する")
}

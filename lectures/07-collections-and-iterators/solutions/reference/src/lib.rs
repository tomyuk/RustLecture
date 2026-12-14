//! 第7回の題材：ログの列を、借用したまま絞り込み、数え、変更し、最後に消費する。
//!
//! 五つの関数は、要素の受け取り方が全部違う。
//! `select` は `&Record`、`count_*` は `&Record` から `Level` の複製、
//! `redact` は `&mut Record`、`into_messages` は `Record` そのものを扱う。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}
impl Record {
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

// ---- 第7回：コレクションとイテレータ ----------------------------------------

use std::collections::HashMap;

/// `minimum` 以上の重要度のレコードを選ぶ。
///
/// 戻り値は `Vec<&Record>`：元の列から借りた参照を並べるだけで、`Record` を複製しない。
/// そのため戻り値は `records` より長く使えない（省略規則で寿命がつながっている）。
pub fn select(records: &[Record], minimum: Level) -> Vec<&Record> {
    // iter() は &Record を流す。filter のクロージャは &&Record を受け取る（流れる要素への参照）。
    // Level は PartialOrd を derive しているので >= が使え、宣言順 Info < Warn < Error で比べる。
    records.iter().filter(|r| r.level >= minimum).collect()
}

/// 重要度ごとの件数。for ループ版。
pub fn count_loop(records: &[Record]) -> HashMap<Level, usize> {
    let mut counts = HashMap::new();
    for record in records {
        // entry はキーの場所を一度だけ探す。or_insert(0) は、なければ 0 を入れて &mut usize を返す。
        // Level は Copy なので、record.level をキーとして渡しても record から移動しない。
        *counts.entry(record.level).or_insert(0) += 1;
    }
    counts
}

/// 重要度ごとの件数。fold 版。count_loop と同じ結果になる。
pub fn count_iter(records: &[Record]) -> HashMap<Level, usize> {
    // fold(初期値, |途中の値, 要素| 次の途中の値)。
    // counts を値で受け取って変更し、値で返す。所有権が一周するので複製は起きない。
    records.iter().fold(HashMap::new(), |mut counts, record| {
        *counts.entry(record.level).or_insert(0) += 1;
        counts
    })
}

/// エラーのメッセージを伏せ字にする。呼び出し元の列をその場で変更する。
pub fn redact(records: &mut [Record]) {
    // iter_mut() は &mut Record を流す。要素の数も順序も変えず、中身だけを変える。
    for record in records.iter_mut() {
        if record.level == Level::Error {
            // 古い String はここで drop され、新しい String が入る。
            record.message = String::from("[redacted]");
        }
    }
}

/// レコードの列を消費して、メッセージだけを取り出す。
pub fn into_messages(records: Vec<Record>) -> Vec<String> {
    // into_iter() は Record を値で流す。r.message は Record から String を移動するだけで、
    // 文字列の中身は複製しない。呼び出し元は records をもう使えない。
    records.into_iter().map(|r| r.message).collect()
}

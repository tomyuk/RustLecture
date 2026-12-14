/// 一行のログ `LEVEL|message` を、最初の `|` で左右に分ける。
///
/// 戻り値の二つの `&str` は `line` の一部を指す。複製はしない。
/// そのため戻り値は `line` の参照元より長く使えない（寿命注釈は省略規則で推論される）。
/// 区切りがない場合や、左右のどちらかが空の場合は `None`。
pub fn split_record(line: &str) -> Option<(&str, &str)> {
    // split_once は区切りの位置で切るので、UTF-8 の文字境界を壊さない。
    let (level, message) = line.split_once('|')?;
    if level.is_empty() || message.is_empty() {
        return None;
    }
    Some((level, message))
}

/// 呼び出し元が所有する `String` の末尾に印を付ける。
///
/// 所有権は受け取らず、可変参照で借りるだけなので、呼び出し元はこの後も `record` を使える。
/// 長さが変わる変更なので `&mut str` ではなく `&mut String` が必要。
pub fn mark_in_place(record: &mut String) {
    record.push_str(" [checked]");
}

/// UTF-8 のバイト数が長い方を返す。同じ長さなら左を返す。
///
/// どちらを返すかは実行時に決まるので、両方の引数と戻り値に同じ `'a` を付ける。
/// これは「戻り値は left と right の両方が有効な間だけ使える」という約束で、寿命を延ばすものではない。
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

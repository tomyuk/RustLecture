/// 入力の同じ文字列を借用し、最初の区切りの左右を返す。
pub fn split_record(line: &str) -> Option<(&str, &str)> {
    let (level, message) = line.split_once('|')?;
    if level.is_empty() || message.is_empty() {
        return None;
    }
    Some((level, message))
}
/// 所有権を取らず、元のStringを更新する。
pub fn mark_in_place(record: &mut String) {
    record.push_str(" [checked]");
}
/// 戻り値は、二入力がともに有効な範囲で使える。
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

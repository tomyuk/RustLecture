/// 入力の同じ文字列を借用し、最初の区切りの左右を返す。
#[allow(unused_variables)]
pub fn split_record(line: &str) -> Option<(&str, &str)> {
    todo!("第3回: split_recordを実装してください")
}
/// 所有権を取らず、元のStringを更新する。
#[allow(unused_variables)]
#[allow(clippy::ptr_arg)] // スターターでも、長さを変更するAPIの型を保持する
pub fn mark_in_place(record: &mut String) {
    todo!("第3回: mark_in_placeを実装してください")
}
/// 戻り値は、二入力がともに有効な範囲で使える。
#[allow(unused_variables)]
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    todo!("第3回: longerを実装してください")
}

/// 受け取った文字列の末尾へ、空白付きの固定マーカーを一度追加して返す。
pub fn mark_record(mut record: String) -> String {
    record.push_str(" [checked]");
    record
}

/// 加工前のUTF-8バイト数と、マーカー追加後の文字列を返す。
pub fn mark_and_measure(record: String) -> (String, usize) {
    let original_bytes = record.len();
    let marked = mark_record(record);
    (marked, original_bytes)
}

/// 元の内容を保持する文字列と、それから独立した加工済み文字列を返す。
pub fn keep_and_mark(original: String) -> (String, String) {
    let marked = mark_record(original.clone());
    (original, marked)
}

#[cfg(test)]
mod tests {
    use super::{keep_and_mark, mark_and_measure, mark_record};

    #[test]
    fn marker_is_appended() {
        assert_eq!(mark_record(String::from("INFO")), "INFO [checked]");
    }
    #[test]
    fn empty_is_a_valid_record() {
        assert_eq!(mark_record(String::new()), " [checked]");
    }
    #[test]
    fn japanese_bytes_are_measured_before_marking() {
        assert_eq!(
            mark_and_measure(String::from("記録")),
            (String::from("記録 [checked]"), 6)
        );
    }
    #[test]
    fn clone_retains_original_content() {
        assert_eq!(
            keep_and_mark(String::from("INFO")),
            (String::from("INFO"), String::from("INFO [checked]"))
        );
    }
}

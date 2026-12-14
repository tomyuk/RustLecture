//! 入力。ファイルを読む処理だけをここに置く。テストで差し替えたくなったら、ここを trait にする。

/// ファイル全体を UTF-8 の文字列として読む。
pub(crate) fn read(path: &std::path::Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

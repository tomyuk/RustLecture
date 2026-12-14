//! 出力。表示形式はここ一か所で決める。

/// 集計結果を一行で書く。書き込みの失敗はそのまま返す。
pub(crate) fn write_summary(
    out: &mut dyn std::io::Write,
    s: &crate::Summary,
) -> std::io::Result<()> {
    writeln!(out, "INFO={} WARN={} ERROR={}", s.info, s.warn, s.error)
}

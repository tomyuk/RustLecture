pub(crate) fn write_summary(
    out: &mut dyn std::io::Write,
    s: &crate::Summary,
) -> std::io::Result<()> {
    writeln!(out, "INFO={} WARN={} ERROR={}", s.info, s.warn, s.error)
}

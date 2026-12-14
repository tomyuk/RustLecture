// 期待する診断: error[E0308]（mismatched types: expected `ParseError`, found `String`）
// 失敗の型は関数のシグネチャで一つに決まっている。途中で別の型の Err を返すことはできない。
// 直し方: ParseError { line, reason: "..." } を作る。文字列で返したいなら、
// シグネチャを Result<_, String> に変える（呼び出し側は種類を判別できなくなる）。
#[derive(Debug)]
struct ParseError {
    line: usize,
    reason: &'static str,
}

fn parse_level(text: &str, line: usize) -> Result<u8, ParseError> {
    match text {
        "INFO" => Ok(0),
        "ERROR" => Ok(2),
        "" => Err(ParseError {
            line,
            reason: "empty",
        }),
        other => Err(format!("unknown level: {other}")),
    }
}

fn main() {
    println!("{:?}", parse_level("INFO", 1));
}

// 期待する診断: error[E0277]（`?` couldn't convert the error to `LoadError`）
// ? は Err(e) を返す前に From::from(e) で関数の失敗型へ変換する。
// LoadError に From<ParseIntError> がないので、変換できない。
// 直し方: impl From<ParseIntError> for LoadError を書く、
// または .map_err(LoadError::Number)? と明示的に変換する。
use std::num::ParseIntError;

#[derive(Debug)]
enum LoadError {
    Number(ParseIntError),
}

fn read_count(text: &str) -> Result<u32, LoadError> {
    let n = text.trim().parse::<u32>()?;
    Ok(n)
}

fn main() {
    println!("{:?}", read_count("3"));
    let _ = LoadError::Number;
}

// 期待する診断: error[E0616]（field `info` of struct `Summary` is private）
// 構造体が pub でも、フィールドは個別に pub を付けない限り非公開。
// 外からは info を読めない。読ませたいなら pub フィールドか、読み取り用のメソッドを公開する。
// 直し方: pub info: usize にする、または pub fn info(&self) -> usize を用意する。
mod engine {
    pub struct Summary {
        info: usize,
    }

    pub fn summarize(lines: &[&str]) -> Summary {
        Summary {
            info: lines.iter().filter(|l| l.starts_with("INFO")).count(),
        }
    }
}

fn main() {
    let s = engine::summarize(&["INFO|a", "WARN|b"]);
    println!("{}", s.info);
}

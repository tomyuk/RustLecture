//! 第3節：thread::scope なら、スレッドへ借用を渡せる。
use logsum::parse::{Policy, parse_text};
use std::thread;

fn main() {
    let text = "INFO|起動\nWARN|注意\nERROR|失敗\nINFO|停止";
    let lines: Vec<&str> = text.lines().collect();
    // 前半と後半に分ける。どちらも lines への借用（&[&str]）。
    let (front, back) = lines.split_at(lines.len() / 2);

    // scope を抜ける前に、中で起動したスレッドは必ず join される。
    // だからスレッドは scope より長く生きず、front と back を借用できる（move も 'static も不要）。
    let (a, b) = thread::scope(|s| {
        let left = s.spawn(|| front.iter().filter(|l| l.starts_with("ERROR")).count());
        let right = s.spawn(|| back.iter().filter(|l| l.starts_with("ERROR")).count());
        (left.join().unwrap(), right.join().unwrap())
    });
    println!("errors: front={a} back={b}");

    // scope の後なので、lines はまた自由に使える。
    let parsed = parse_text(&lines.join("\n"), Policy::Stop).expect("サンプルは正しい形式");
    println!("records={}", parsed.records.len());
}

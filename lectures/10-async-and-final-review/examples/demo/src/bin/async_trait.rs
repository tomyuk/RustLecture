//! 第9節：trait の中の async fn（Rust 1.75 から）と、async クロージャ（Rust 1.85 から）。
use std::time::Duration;
use tokio::time::sleep;

/// 行を一つずつ返す入力。実装によって待ち方が違う。
trait LineSource {
    async fn next_line(&mut self) -> Option<String>;
}

/// メモリ上の行。待たずに返す。
struct Memory(Vec<&'static str>);

impl LineSource for Memory {
    async fn next_line(&mut self) -> Option<String> {
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0).to_string())
        }
    }
}

/// 遅い入力のつもり。一行ごとに待つ。
struct Slow(u32);

impl LineSource for Slow {
    async fn next_line(&mut self) -> Option<String> {
        if self.0 == 0 {
            return None;
        }
        sleep(Duration::from_millis(5)).await;
        self.0 -= 1;
        Some(format!("ERROR|slow {}", self.0))
    }
}

/// ジェネリクスで受け取る。dyn LineSource にはできない（async fn を含む trait は dyn 互換でない）。
async fn count_errors<S: LineSource>(source: &mut S) -> usize {
    let mut n = 0;
    while let Some(line) = source.next_line().await {
        if line.starts_with("ERROR") {
            n += 1;
        }
    }
    n
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let mut memory = Memory(vec!["INFO|a", "ERROR|b", "ERROR|c"]);
        let mut slow = Slow(2);
        println!("memory errors = {}", count_errors(&mut memory).await);
        println!("slow errors = {}", count_errors(&mut slow).await);

        // async クロージャ：呼ぶと Future を返すクロージャ。
        let double = async |n: u32| {
            sleep(Duration::from_millis(1)).await;
            n * 2
        };
        println!("double(21) = {}", double(21).await);
    });
}

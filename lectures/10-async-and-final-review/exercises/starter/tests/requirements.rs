//! 第10回の要求。授業内6件、事後課題4件（`--ignored` で実行）。
//!
//! `start_paused = true` のテストでは Tokio の時計が止まっていて、全タスクが待ちに入ると
//! 次の時刻まで自動で進む。数秒の待ちを含むテストも一瞬で終わり、結果も毎回同じになる。

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use logsum::fetch::{FakeFetch, FetchError, FileFetch, fetch_all, fetch_until};
use logsum::parse::Policy;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn fake() -> FakeFetch {
    FakeFetch::default()
        .with("fast", ms(10), "INFO|a\nERROR|b\n")
        .with("slow", ms(500), "WARN|c\n")
        .with("broken", ms(10), "INFO|a\nbroken\n")
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[tokio::test(start_paused = true)]
async fn all_within_limit() {
    let results = fetch_all(fake(), names(&["slow", "fast"]), ms(1000), Policy::Stop).await;
    let counts: Vec<_> = results
        .iter()
        .map(|r| r.as_ref().unwrap().records.len())
        .collect();
    // 終わる順は fast が先だが、結果は入力の順（slow, fast）に並ぶ。
    assert_eq!(counts, vec![1, 2]);
}

#[tokio::test(start_paused = true)]
async fn slow_source_times_out() {
    let results = fetch_all(fake(), names(&["fast", "slow"]), ms(100), Policy::Stop).await;
    assert!(results[0].is_ok());
    assert!(matches!(&results[1], Err(FetchError::TimedOut { name, .. }) if name == "slow"));
}

#[tokio::test(start_paused = true)]
async fn runs_concurrently() {
    let start = tokio::time::Instant::now();
    let _ = fetch_all(
        fake(),
        names(&["slow", "slow", "slow"]),
        ms(1000),
        Policy::Stop,
    )
    .await;
    // 500ms の待ちが三つでも、同時に待つので全体は約500ms。
    assert!(start.elapsed() < ms(600));
}

#[tokio::test(start_paused = true)]
async fn missing_source_is_io_error() {
    let results = fetch_all(fake(), names(&["absent"]), ms(100), Policy::Stop).await;
    assert!(matches!(&results[0], Err(FetchError::Io { name, .. }) if name == "absent"));
}

#[tokio::test(start_paused = true)]
async fn parse_error_keeps_name() {
    let results = fetch_all(fake(), names(&["broken"]), ms(100), Policy::Stop).await;
    assert_eq!(
        results[0].as_ref().unwrap_err().to_string(),
        "broken: 2行目: 区切り文字 | がありません"
    );
}

#[tokio::test(start_paused = true)]
async fn deadline_returns_partial_results() {
    let partial = fetch_until(fake(), names(&["slow", "fast"]), ms(100), Policy::Stop).await;
    assert_eq!(partial.done.len(), 1);
    assert_eq!(partial.done[0].0, "fast");
    assert_eq!(partial.pending, names(&["slow"]));
}

#[tokio::test(start_paused = true)]
#[ignore = "事後課題: --ignoredで実行"]
async fn deadline_long_enough_for_all() {
    let partial = fetch_until(fake(), names(&["slow", "fast"]), ms(1000), Policy::Stop).await;
    let done: Vec<_> = partial.done.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(done, vec!["slow", "fast"]);
    assert!(partial.pending.is_empty());
}

#[tokio::test(start_paused = true)]
#[ignore = "事後課題: --ignoredで実行"]
async fn skip_policy_in_async_path() {
    let results = fetch_all(fake(), names(&["broken"]), ms(100), Policy::Skip).await;
    assert_eq!(results[0].as_ref().unwrap().rejected.len(), 1);
}

#[tokio::test]
#[ignore = "事後課題: --ignoredで実行"]
async fn file_fetch_reads_fixture() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/second.log");
    let results = fetch_all(
        FileFetch,
        vec![path.display().to_string()],
        ms(5000),
        Policy::Stop,
    )
    .await;
    assert_eq!(results[0].as_ref().unwrap().records.len(), 2);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn cli_timeout_flag_uses_async_path() {
    let output = Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args([
            "app.log",
            "second.log",
            "--timeout-ms",
            "5000",
            "--top",
            "0",
        ])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "files=2 INFO=2 WARN=3 ERROR=3 rejected=0\n"
    );
}

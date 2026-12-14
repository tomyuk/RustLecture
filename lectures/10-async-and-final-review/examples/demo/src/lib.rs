use std::time::Duration;
use tokio::time::{error::Elapsed, sleep, timeout};
pub async fn wait_value(value: u32, delay: Duration) -> u32 {
    sleep(delay).await;
    value
}
pub async fn collect_pair() -> Result<(u32, u32), tokio::task::JoinError> {
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(async { (0, wait_value(3, Duration::from_millis(10)).await) });
    tasks.spawn(async { (1, wait_value(5, Duration::from_millis(20)).await) });
    let mut values = [0; 2];
    while let Some(result) = tasks.join_next().await {
        let (index, value) = result?;
        values[index] = value;
    }
    Ok((values[0], values[1]))
}
pub async fn bounded_value(delay: Duration, limit: Duration) -> Result<u32, Elapsed> {
    timeout(limit, wait_value(7, delay)).await
}
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    tokio::task::spawn_blocking(move || values.into_iter().map(u64::from).sum()).await
}

#![allow(unused_imports)] // 未実装関数用の配布済みimport
use std::time::Duration;
use tokio::time::{error::Elapsed, sleep, timeout};
#[allow(unused_variables)]
pub async fn wait_value(value: u32, delay: Duration) -> u32 {
    todo!("第10回: wait_valueを実装してください")
}
#[allow(unused_variables)]
pub async fn collect_pair() -> Result<(u32, u32), tokio::task::JoinError> {
    todo!("第10回: collect_pairを実装してください")
}
#[allow(unused_variables)]
pub async fn bounded_value(delay: Duration, limit: Duration) -> Result<u32, Elapsed> {
    todo!("第10回: bounded_valueを実装してください")
}
#[allow(unused_variables)]
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    todo!("第10回: blocking_sumを実装してください")
}

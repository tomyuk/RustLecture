use lecture10_reference::*;
fn main() {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("runtime")
        .block_on(async {
            let pair = collect_pair().await.expect("fixed tasks");
            println!("pair={pair:?}");
            let result = bounded_value(
                std::time::Duration::from_millis(20),
                std::time::Duration::from_millis(1),
            )
            .await;
            println!("timed_out={}", result.is_err());
        });
}

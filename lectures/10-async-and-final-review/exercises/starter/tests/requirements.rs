use lecture10_starter::*;

use std::time::Duration;
#[test]
fn wait_returns() {
    run(async {
        assert_eq!(wait_value(9, Duration::from_secs(1)).await, 9);
    });
}
#[test]
fn pair_values() {
    run(async {
        assert_eq!(collect_pair().await.unwrap(), (3, 5));
    });
}
#[test]
fn overlap_waits() {
    run(async {
        let start = tokio::time::Instant::now();
        collect_pair().await.unwrap();
        assert!(start.elapsed() >= Duration::from_millis(20));
        assert!(start.elapsed() < Duration::from_millis(30));
    });
}
#[test]
fn times_out() {
    run(async {
        assert!(
            bounded_value(Duration::from_secs(10), Duration::from_secs(1))
                .await
                .is_err()
        );
    });
}
#[test]
fn within_limit() {
    run(async {
        assert_eq!(
            bounded_value(Duration::from_secs(1), Duration::from_secs(10))
                .await
                .unwrap(),
            7
        );
    });
}
#[test]
fn future_is_lazy() {
    run(async {
        let start = tokio::time::Instant::now();
        let future = wait_value(1, Duration::from_secs(1));
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(future.await, 1);
    });
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn blocking_values() {
    run(async {
        assert_eq!(blocking_sum(vec![1, 2, 3]).await.unwrap(), 6);
    });
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn blocking_empty() {
    run(async {
        assert_eq!(blocking_sum(vec![]).await.unwrap(), 0);
    });
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn wide_sum() {
    run(async {
        assert_eq!(
            blocking_sum(vec![u32::MAX, u32::MAX]).await.unwrap(),
            8_589_934_590
        );
    });
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn cancelled_future_drops_local_state() {
    run(async {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        struct Probe(Arc<AtomicUsize>);
        impl Drop for Probe {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let count = Arc::new(AtomicUsize::new(0));
        let count2 = Arc::clone(&count);
        let future = async move {
            let _probe = Probe(count2);
            tokio::time::sleep(Duration::from_secs(10)).await;
        };
        assert!(
            tokio::time::timeout(Duration::from_secs(1), future)
                .await
                .is_err()
        );
        assert_eq!(count.load(Ordering::SeqCst), 1);
    });
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("test runtime")
        .block_on(future)
}

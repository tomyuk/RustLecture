# 配布コードを読む

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [scoped](../../../examples/demo/src/bin/scoped.rs) | 3 | `thread::scope` で借用を分けて渡す |
| [rc_vs_arc](../../../examples/demo/src/bin/rc_vs_arc.rs) | 4〜5 | `Rc<RefCell>` と `Arc<Mutex>` で同じカウンタ |
| [atomic_rwlock](../../../examples/demo/src/bin/atomic_rwlock.rs) | 6 | `AtomicUsize` と `RwLock` |
| [worker_pool](../../../examples/demo/src/bin/worker_pool.rs) | 8 | 本数を固定したワーカーと、結果の並べ直し |
| [rayon_paths](../../../examples/demo/src/bin/rayon_paths.rs) | 8 | 順次・`scope`・rayon の三通りで同じ集計になること |

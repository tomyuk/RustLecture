# 演習・事後課題・設計課題

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../../../examples/diagnostics/rejected.rs) | `Rc` は `Send` でない |
| [refcell_shared.rs](../../../examples/diagnostics/refcell_shared.rs) | `RefCell` は `Sync` でない |
| [spawn_borrow.rs](../../../examples/diagnostics/spawn_borrow.rs) | `spawn` のクロージャはローカル変数を借用できない |
| [moved_twice.rs](../../../examples/diagnostics/moved_twice.rs) | 一つの値を二つのスレッドへ `move` できない |

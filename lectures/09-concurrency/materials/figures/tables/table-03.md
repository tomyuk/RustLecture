# 共有状態：`Arc` と `Mutex`

| 役割 | 単一スレッド | 複数スレッド |
| --- | --- | --- |
| 所有を共有する | `Rc<T>` | `Arc<T>` |
| 共有したまま変更する | `RefCell<T>`（`borrow_mut`） | `Mutex<T>`（`lock`） |
| 規則に違反したとき | `borrow_mut` がパニック | `lock` が待つ |
| 整数一つだけなら | `Cell<usize>` | `AtomicUsize` |

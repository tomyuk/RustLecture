# 演習と事後課題

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../../../examples/diagnostics/rejected.rs) | `async fn` の戻り値は値ではなく Future |
| [await_outside_async.rs](../../../examples/diagnostics/await_outside_async.rs) | `.await` は `async` の中でだけ |
| [borrowed_future.rs](../../../examples/diagnostics/borrowed_future.rs) | `'static` を要求する関数に、借用する Future は渡せない |
| [recursive_async.rs](../../../examples/diagnostics/recursive_async.rs) | 再帰する `async fn` は箱に入れる |

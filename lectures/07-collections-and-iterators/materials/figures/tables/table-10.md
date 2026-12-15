# 演習・事後課題・設計課題

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../../../examples/diagnostics/rejected.rs) | `into_iter` で消費した `Vec` は使えない |
| [fn_mut_as_fn.rs](../../../examples/diagnostics/fn_mut_as_fn.rs) | `Fn` のクロージャは捕まえた変数を書き換えられない |
| [fn_once_as_fn_mut.rs](../../../examples/diagnostics/fn_once_as_fn_mut.rs) | 値を手放すクロージャは一回しか呼べない |
| [collect_unknown.rs](../../../examples/diagnostics/collect_unknown.rs) | `collect` の集め先が決まらない |

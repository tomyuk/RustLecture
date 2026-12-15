# `iter`・`iter_mut`・`into_iter`

| メソッド | 流れる要素 | 元のコレクション | `for` での書き方 |
| --- | --- | --- | --- |
| `iter()` | `&T` | そのまま残る | `for x in &v` |
| `iter_mut()` | `&mut T` | 中身が変わりうる | `for x in &mut v` |
| `into_iter()` | `T` | 消費されて使えなくなる | `for x in v` |

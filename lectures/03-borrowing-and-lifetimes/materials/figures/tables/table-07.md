# この講座で育てるCLI：logsum

| 関数 | 受け取るもの | 返すもの | この関数で確かめること |
| --- | --- | --- | --- |
| `split_line` | `&str` | `Option<LineView<'_>>` | 入力の一部を返す。複製しない。省略規則 |
| `content_lines` | `&str` | `Vec<&str>` | `Vec` は新しく作るが、要素は入力を借りる |
| `longest_message` | `&[LineView<'a>]` | `Option<&'a str>` | スライスの借用と、要素が指す本文の寿命を書き分ける |
| `normalize_level` | `&mut String` | なし | 所有権を取らずに変更する。長さが変わるので `&mut String` |

# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `ascii` | 最初の区切りで分ける | 授業内 |
| `japanese` | 日本語の内容を保持 | 授業内 |
| `missing` | 区切りなしはNone | 授業内 |
| `empty_fields` | 左右どちらの空もNone | 授業内 |
| `extra_delimiter` | 後続の区切りをメッセージへ残す | 授業内 |
| `in_place` | 元のStringを更新 | 授業内 |
| `longer_left` | 左が長ければ左 | 事後課題 |
| `longer_right` | 右が長ければ右 | 事後課題 |
| `tie` | 同長なら左 | 事後課題 |
| `longer_empty` | 両方空でも有効 | 事後課題 |

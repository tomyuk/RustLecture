# テストが落ちたら、失敗の出力を読む

| コマンド | 実行するテスト |
| --- | --- |
| `cargo test --test requirements higher` | 名前に `higher` を含むテスト |
| `cargo test --test requirements -- --exact higher_levels_also_count` | 名前が完全に一致するテスト |
| `cargo test --lib gate::` | ライブラリの単体テストのうち `gate::` で始まるもの |
| `cargo test -- --nocapture` | 成功したテストの標準出力も表示する |
| `cargo test -- --test-threads=1` | テストを一つずつ順に実行する |

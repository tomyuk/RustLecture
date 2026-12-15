# 配布コードを読む

| 項目 | 何を待つか | 戻り値 | この回の論点 |
| --- | --- | --- | --- |
| `Fetch` / `FileFetch` / `FakeFetch` | 読み込み元 | `impl Future<Output = io::Result<String>> + Send` | trait と `Send`、テスト用の差し替え |
| `fetch_one`（非公開） | 一つの読み込み | `Result<Parsed, FetchError>` | `timeout` は Future の `drop` |
| `fetch_all` | すべての読み込み | `Vec<Result<Parsed, FetchError>>` | `JoinSet`、`Arc`、`Send + 'static`、入力順 |
| `fetch_until` | 全体の締め切り | `Partial { done, pending }` | `select!`、残りのタスクの中止 |

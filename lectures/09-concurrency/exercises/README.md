# 第9回 授業内演習

`logsum` の複数ファイルの読み込みを並行にする。`thread::scope` でファイルごとにスレッドを立てる版と、rayon の `par_iter` で書く版を作り、`--mode` で順次版と切り替えて同じ出力になることを確かめる。

## 実装の契約

`src` の他のmoduleは第8回の完成例と同じで、`--mode` 引数（`cli.rs`）と分岐（`app::load_all`）は配布済み。自分の第8回の解答を使ってもよい。対象は `src/batch.rs` の二つの関数で、`Cargo.toml` には `rayon = "=1.12.0"` が加わっている。

### load_scoped

`thread::scope` の中で、`paths` の各要素について `scope.spawn` を先にすべて呼んでから、入力順に `join` する。`paths` は借用のまま渡し、`clone` しない。`join` の `Err`（panic）は `resume_unwind` で伝え直し、結果は `Result<Vec<_>, _>` へ `collect` する。

### load_rayon

`paths.par_iter().map(..).collect()` で書く。`for_each` と `Mutex<Vec<_>>` で集めない。結果は入力順、失敗は入力順で最初のものを返す。

## 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 設計課題

`logsum` に、同時に動かすスレッドの数の上限 `--jobs N` を加える。今の `load_scoped` はファイルの数だけスレッドを立て、`load_rayon` は論理CPUの数のプールを使う。どちらも利用者が上限を決められない。

### 要求

- `--jobs N` を `--mode scoped` と `--mode rayon` の両方で有効にする。`N` は1以上。省略したときの振る舞いは今と同じにする。
- 上限があっても、結果は入力順、失敗は入力順で最初のものを報告する。
- `--jobs 0` は使い方の誤り（終了コード2）として、ファイルを読む前に断る。
- `--mode sequential` と `--jobs` を同時に指定したときの振る舞いは自分で決め、READMEに書く。

関数のシグネチャ、`N` をどの型で持つか、上限の実現方法（`chunks` で区切って順に `scope` を回す、ワーカー数を固定してチャネルで配る、rayon の `ThreadPoolBuilder` で専用のプールを作る、など）は自分で決める。

### 受け入れ条件

[design/acceptance.rs](design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストはバイナリを外から起動して、標準出力・標準エラー・終了コードだけを確かめる。

```sh
cd lectures/09-concurrency/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

| テスト | 確かめる振る舞い |
| --- | --- |
| `scoped_with_one_job_matches_sequential` | `--mode scoped --jobs 1` が順次版と同じ出力 |
| `rayon_with_two_jobs_matches_sequential` | `--mode rayon --jobs 2` が順次版と同じ出力 |
| `many_files_with_few_jobs` | 50ファイルを3本で読んでも順次版と同じ出力 |
| `zero_jobs_is_usage_error` | `--jobs 1` は受け付け、`--jobs 0` は終了コード2 |
| `failure_is_reported_in_input_order` | 上限があっても、入力順で先の失敗（存在しないファイル）を報告 |

加えて、自分で決めたシグネチャに対する単体テストか統合テストを二つ以上書く。そのうち一つは、上限が実際に守られていることを確かめるものにする（たとえば、同時に動いている数を `AtomicUsize` で数え、その最大値が `N` 以下であることを確かめる）。

### 提出物

- 実装と、受け入れテスト5件・自作テスト2件以上の実行結果。
- 設計メモ（A4一枚程度）：上限の実現方法を二つ以上比べ、選んだ理由。比べる観点は、スレッドの起動回数、遅いファイルが一つあるときの待ち方、`Send`・`'static` の条件、`--mode` ごとのコードの重複。

### 評価の観点

| 観点 | 配点 | 基準 |
| --- | --- | --- |
| 受け入れ条件 | 30% | 5件すべて成功。一部のみなら件数に比例 |
| 上限の検証 | 25% | 同時実行数を測るテストがあり、上限を外すと失敗することを示している |
| 設計の比較 | 25% | 二つ以上の方式を、観点を挙げて比べている。選ばなかった方式の利点も書いている |
| 型と境界 | 20% | `N` の型と検査の場所（clapの値の検査か、実行時の検査か）を理由とともに説明している |

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

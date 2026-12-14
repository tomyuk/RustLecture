# 第9回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## load_scoped

`thread::scope` の中で、`paths` の各要素について `scope.spawn` を先にすべて呼んでから、入力順に `join` する。`paths` は借用のまま渡し、`clone` しない。`join` の `Err`（panic）は `resume_unwind` で伝え直し、結果は `Result<Vec<_>, _>` へ `collect` する。

## load_rayon

`paths.par_iter().map(..).collect()` で書く。`for_each` と `Mutex<Vec<_>>` で集めない。結果は入力順、失敗は入力順で最初のものを返す。

## 設計課題（--jobs）の解答例の方針

講師用の確認に使った実装は次の形で、受け入れテスト5件が成功する。唯一の正解ではない。

- `cli.rs`：`#[arg(long, value_parser = clap::value_parser!(u16).range(1..))] pub jobs: Option<u16>`。0 を clap の値の検査で断るので、終了コード2になる。
- `--mode scoped`：`args.paths.chunks(n)` ごとに `load_scoped` を呼び、結果を順に `extend` する。最初の `Err` で止まるので、失敗は入力順で最初のものになる。チャンクの中の最も遅いファイルを待ってから次へ進むため、遅いファイルが一つあると全体が待たされる。
- `--mode rayon`：`ThreadPoolBuilder::new().num_threads(n).build()?` で専用のプールを作り、`pool.install(|| load_rayon(..))` で中の `par_iter` をそのプールで動かす。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0277の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

最大32ファイル、ファイル全体読取。一スレッドずつの生成に失敗するOS資源枯渇は独自エラーへ変換していない。パニック経路の故障注入や性能比較は未実施。

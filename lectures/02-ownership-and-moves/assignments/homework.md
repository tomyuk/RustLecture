# 第2回 事後課題

目安1〜2時間。授業内のA・Bが成功してから取り組む。

## 独立した原文と加工結果

starter/src/lib.rsのkeep_and_markを実装する。引数はString、戻り値は(String, String)。第1項目は入力と同じ内容、第2項目はmark_recordによる加工結果。二つは独立した所有する文字列で、後で個別に変更できること。

original.clone()を一度使い、複製をmark_recordへ渡す。空入力と日本語も扱う。呼び出し元の元の名前が自動的に復活するわけではないため、返された二つを受け取る。

```sh
cd lectures/02-ownership-and-moves/exercises/starter
cargo test --locked -- --ignored
```

保留の4件が成功したら、該当テストのignore属性を外す。以後は通常のcargo testで確認する。ignoreを外した後の--ignoredは対象0件になるため、実行件数に注意する。

## 小例と説明

ムーブ、i32のCopy、Stringのcloneを使う短いプログラムを一つずつ作り、元の名前を後で使えるか説明する。二つのStringが独立しているかも確認する。意図的な失敗例を作る場合は通常の成功プロジェクトと分け、期待する診断を明記する。

A・Bまたはkeep_and_markに独自テストを一つ追加し、どの誤りを検出するか説明する。末尾空白、既存マーカーなどが候補になる。

## 完了条件と評価

通常のcargo testで配布10件と独自テストが成功し、0件失敗・0件ignoredであること。cargo fmt --all -- --check、cargo clippy --all-targets --locked -- -D warningsも実行する。

評価は、動作35点、テスト20点、所有権図・診断予測25点、cloneの理由と制約10点、再現性10点。講座全体の「各回の課題30%」の内部評価として扱い、全体の配分は変更しない。

ソース、テスト、実行結果、所有権図、小例3本、設計メモを提出する。未完了は未完了箇所を明記する。

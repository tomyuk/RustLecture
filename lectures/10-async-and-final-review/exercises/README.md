# 第10回 授業内演習

通信の代わりに非同期タイマーで待つ処理を使い、二つの待機の同時進行、タイムアウト、キャンセル、ブロッキング処理を確認する。

## 実装の契約

### wait_value

tokio::time::sleepをawaitしてからvalueを返す。std::thread::sleepでは現在の実行スレッドを止めてしまう。

### collect_pair

JoinSetへ二つの待機処理を登録する。完了した順に受け取っても、インデックスで出力順を元へ戻す。JoinErrorは?で呼び出し元へ返す。

### bounded_value

timeoutへ期限とwait_valueのFutureを渡してawaitする。Elapsedを正常値7に置き換えて隠さない。

### blocking_sum

所有するVecをspawn_blockingのクロージャへmoveし、u64へ変換して合計する。JoinHandleをawaitしてJoinErrorも返す。

## 進め方

1. starter/src/lib.rsと配布済みの型を読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

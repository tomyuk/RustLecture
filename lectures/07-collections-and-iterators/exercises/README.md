# 第7回 授業内演習

レベルでログを絞り、レベル別に件数を数える。読む、書き換える、所有値を取り出す走査を比較する。

## 実装の契約

### select

iterで共有参照を取り、minimum以上を残してVec<&Record>へ集める。元のRecordは複製せず、入力が保持する内容を借りる。

### count_loop

HashMapのentryで初期値0を作り、各レベルを1ずつ増やす。存在しないキーを添字で決め付けない。

### count_iter

foldの初期状態を空のHashMapとし、各反復で更新したmapを返す。loop版と意味を合わせる。

### redact

iter_mutで要素への可変参照を得る。Vecの長さを変えず、Errorのmessageだけ置き換える。

### into_messages

into_iterでRecordを所有値として取り出す。r.messageをムーブしてVec<String>に集める。

## 進め方

1. starter/src/lib.rsと配布済みの型を読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. diagnostics/rejected.rsの可否を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

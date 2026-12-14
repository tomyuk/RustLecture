# 第10回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## wait_value

tokio::time::sleepをawaitしてからvalueを返す。std::thread::sleepでは現在の実行スレッドを止めてしまう。

## collect_pair

JoinSetへ二つの待機処理を登録する。完了した順に受け取っても、インデックスで出力順を元へ戻す。JoinErrorは?で呼び出し元へ返す。

## bounded_value

timeoutへ期限とwait_valueのFutureを渡してawaitする。Elapsedを正常値7に置き換えて隠さない。

## blocking_sum

所有するVecをspawn_blockingのクロージャへmoveし、u64へ変換して合計する。JoinHandleをawaitしてJoinErrorも返す。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0308の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

ネットワークの実通信、実時間の速度測定、強制的なCPU停止は確認していない。非同期化は最終成果物の必須条件ではない。

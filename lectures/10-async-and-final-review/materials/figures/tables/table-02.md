# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `wait_value` | tokio::time::sleepをawaitしてからvalueを返す。std::thread::sleepでは現在の実行スレッドを止めてしまう。 |
| `collect_pair` | JoinSetへ二つの待機処理を登録する。完了した順に受け取っても、インデックスで出力順を元へ戻す。JoinErrorは?で呼び出し元へ返す。 |
| `bounded_value` | timeoutへ期限とwait_valueのFutureを渡してawaitする。Elapsedを正常値7に置き換えて隠さない。 |
| `blocking_sum` | 所有するVecをspawn_blockingのクロージャへmoveし、u64へ変換して合計する。JoinHandleをawaitしてJoinErrorも返す。 |

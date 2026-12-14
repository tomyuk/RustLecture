# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `accepted_work` | 条件を満たす合成WorkPacket | 授業内 |
| `wrong_target` | 作業PRのmain宛を拒否 | 授業内 |
| `prototype_cannot_merge` | Prototypeの無審査統合を拒否 | 授業内 |
| `stale_evidence` | 古い版の検証を拒否 | 授業内 |
| `not_run_is_not_pass` | 未実行のactを拒否 | 授業内 |
| `follow_up_required` | Follow-upの識別子が必要 | 授業内 |
| `accepted_release` | 条件を満たす合成ReleasePacket | 事後課題 |
| `direct_release_rejected` | 作業Branchからmainを拒否 | 事後課題 |
| `release_stale_and_missing_docs` | 古い証拠と文書不足を拒否 | 事後課題 |
| `release_requires_sustain` | 次Manifestの欠落を拒否 | 事後課題 |

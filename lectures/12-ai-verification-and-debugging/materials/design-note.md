# 第12回 教材の設計差分

Author: Tomoyuki Kano

## 保存

既存シラバスの到達目標（説明と証拠の区別、候補ごとの問題の切り分け、固定した契約による局所的な修正の検証）、120分の配分、三つの候補を同じ契約で比べる構成を保存した。

## 変換

題材を第11回と同じ `logsum --fail-on` に揃えた。候補は、講座外の小さな関数への合成案（filter-first・panic-on-invalid・extra-clone）から、第11回の starter に当てる差分（exit-early・count-rejected・extra-clone）に替えた。starter は `todo!` を埋める形から、不具合を含む実装を直す形に替えた。

## 補完

失敗の出力の読み方、テスト名での絞り込み、`RUST_BACKTRACE`、`dbg!`、反例の縮小（minimize の例と汎用の `shrink`）、回帰テストの置き場所、実行した範囲の報告を加えた。`process::exit` がデストラクタを実行しないことを Java の `System.exit` と比べ、同じ誤解から作ったテストを Python で、縮小を Ruby で示した。

## 未解決・逸脱リスク

実AIの出力のばらつきは扱っていない。三つの提案は教材のために用意した差分で、実際のAIの提案の分布を代表するものではない。Windows での終了コードの扱いと、GitHub Actions 以外の CI での表示は未検証。

学習効果と実受講者の所要時間は未検証。

## 更新方針

受講後の質問から、デバッグの道具の節の分量を見直す。提案の差分は第11回の starter の変更に合わせて作り直し、verify-ai-course.py で判定を確かめる。

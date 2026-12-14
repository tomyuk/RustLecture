# 第13回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## evaluate_work

Issue、専用Branch、develop宛、現在の版に一致する検証、local act、監査、文書、レビューを確認する。未実行を成功へ変換しない。

## evaluate_release

developからmainのRelease PRと、統合済みの成果物、同じ版の統合検証、完全監査、文書、次Manifestを確認する。単なるタグ作成をリリース完了としない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0004の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

模擬パケットの値は合成データであり、実際のGitHub Issue・PR・CI実行の証明ではない。専用Branch作成とDocker接続は現環境で拒否されたため、完全な運用適合は未達。

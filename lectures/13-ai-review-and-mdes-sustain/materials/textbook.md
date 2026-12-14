# 第13回 講義テキスト：AI協働のT-RDE監査とMDESの継続

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「変更を採用してよい根拠と、次の問題へ引き継ぐ条件は何か。」です。要求から実装へ生じた意味差分を監査し、作業PRとRelease PRの条件を分ける。統合の証拠を模擬パケットで確認し、Sustainから次のManifestへつなぐ。

この本文は、授業中の参照と授業後の自習を兼ねています。授業ではすべての段落を読み上げず、コードを読む、実行結果を予測する、実行して確かめる、理由を説明する、の順で演習を中心に進めます。Python・Ruby・JavaでAIの提案をレビューした経験があれば、それと比べながら読むと、Rustで型とテストが肩代わりする部分が見えやすくなります。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 要求・設計・実装の差分を再確認 |
| 15〜40分 | T-RDEと作業PRの統合条件 |
| 40〜65分 | Release PRと証拠の版の一致 |
| 65〜105分 | 演習：模擬ゲート、監査、Sustain計画 |
| 105〜120分 | 次Manifestと全体の振り返り |

## 1. MDESの四相を、単発の作業一覧にしない

Manifestは問題と価値仮説を明らかにし、Designは代替案と解決構造を考え、Evolveは探索・実装・検証を行い、Sustainは統合・運用知識・次の問題へつなぎます。Sustainを「終わった」と閉じるのではなく、観察した結果から次のManifestへ戻します。

四相は一度だけ順番に通過する承認書類ではありません。検証で仮説が崩れたらDesignやManifestへ戻れます。ただし戻った理由をIssue、ADR、仕様、テスト、T-RDEなどへ残し、いつの前提で何を採用したかを追えるようにします。

## 2. T-RDEと、通常のコードレビューを分ける

T-RDEはTest-with-Resonant Deviation Evaluatorとして、元のManifest、Design、Issue、ADR、Test Specから意味がどう変わったかを監査します。型検査やテストの点数をもう一度付ける作業ではありません。

保存、変換、補完、未解決、逸脱リスク、次回更新方針を記します。正しいコードでも元の要求を狭めていれば採用できないことがあり、実装上の改善が妥当でも説明が未検証の保証へ強まっていれば修正が必要です。

![MDES：Sustainから次のManifestへ戻る。Manifest：問題・価値仮説・非目標・条件。Design：代替案・ADR・テスト設計。Evolve：Prototype・Test First・CI。Sustain：監査・統合・運用知識・次の問い](figures/mdes-cycle.png)

図：MDES：Sustainから次のManifestへ戻る。

## 3. 元仕様より強い主張を検出する

フィルタ機能のテストが通っただけで、任意のサイズのログを高速に処理できる、全OSで安全、あらゆる不正入力を検出する、と書くことはできません。確認した契約と入力、実行環境を明記します。

AIが作ったREADMEやPR説明も監査の対象です。コード差分にない宣伝上の強い保証が紛れ込むことがあります。第12回で集めた証拠と照らし、未確認の性能や運用条件はそのまま未確認として残します。

## 4. 作業PRはdevelopへの統合審査

各作業の専用BranchからdevelopへPRを出し、Issueの目的、差分、テスト、local act、T-RDE、既知制約、Follow-upをレビューします。mainとdevelopへ直接編集・直接コミット・PRを経ないpushやmergeをしない規則は、人間にもAIにも適用されます。

今回の教材作成では専用Branchの作成が環境に拒否され、既存の作業草稿として残っています。この事情は例外として自動的に適合へ変換できません。教材を読んだことと、このリポジトリで標準の統合経路を実施したことを区別します。

![作業の統合とリリースを分ける。専用の作業Branch：Issue単位の変更と検証。develop：作業PRをレビューして統合。main：Release PRの審査後にリリース](figures/work-release.png)

図：作業の統合とリリースを分ける。

## 5. 検証の後で変えたら、証拠も更新する

リビジョンAをテストしてからBへ変更した場合、Aの成功をBの成功として使えません。ソースの版、固定テストの版、実行コマンド、環境、結果を結び付けます。作業中の未コミット差分があるなら、コミットIDだけで対象を特定せず、実際のファイル群のハッシュも記録します。

WorkPacketのrevisionとverified_revisionはこの考え方の模擬です。文字列が一致するだけで、本物のCI実行を証明するものではありません。GitHub、保護Branch、署名、CIログへの照会など、実際の信頼境界の検証は別に必要です。

## 6. Release PRは、作業PRの繰り返しではない

リリースは、統合済みのdevelopからmainへ別のRelease PRを出して判断します。対象外の未完成差分が含まれていないか、統合後のテスト、完全T-RDE、Release Note、移行手順、既知制約、運用文書、次Manifestを確認します。

本教材の簡単なReleasePacketは、完全監査のAcceptだけを自動通過させる保守的な学習用方針を選んでいます。原文にはAccept with Follow-up Issueもあり、その判断を一律に禁じる原規則だとは主張しません。実務では許容するリスクと未解決Issueを人が明示して判断します。

## 7. Follow-upを、未解決を隠す場所にしない

Accept with Follow-up Issueは、未解決が何で、developへ統合してよい既知のリスクかを判断したうえで使います。単に「後で直す」と書くこととは違います。作業単位、受け入れ条件、依存関係、次に検証する仮説を残します。

重要な権限の弱体化や、失敗を正常として扱う契約違反を、無条件でFollow-upへ逃がしてはいけません。Request ChangesとRejectのどちらを選ぶかも、元の問題とリスクへ戻って説明します。

## 8. Sustainは、実装から運用知識を残す

利用者に見える変更だけでなく、固定の入力形式、全体読み込み、失敗時の停止、未確認の性能をRelease Noteと運用文書に残します。障害が起きたときの再現方法、復旧の手掛かり、戻す場合の条件も記録します。

Knowledge Baseへのミラーリングは必要に応じて行うもので、特定アプリへの書き込みが常に必須ではありません。MDES-Orbitへの移行も将来の拡張です。今回はリポジトリ内に判断の来歴を残し、未実施の外部連携を完了済みに見せないことを優先します。

![現在の変更に、現在の証拠があるか。検証した版A：テスト・CI・監査の対象。その後の変更B：追加差分は未確認。必要な更新：Bを対象に検証・レビューを更新](figures/current-evidence.png)

図：現在の変更に、現在の証拠があるか。

### 小さな独立例で判断の範囲を分ける

以下は型や判定の形を理解するための例で、実際のGitHub・AI・CIの証拠を作るものではありません。

#### 確認例1：保存された意味を、具体的な値へ対応させる

<!-- standalone -->
```rust
fn strict_before_filter(parsed_all: bool, filtered: bool) -> bool { parsed_all && filtered }
fn main() { assert!(!strict_before_filter(false, true)); }
```

T-RDEの「保存」欄には、単に互換性と書くのでなく、全行を検証してから抽出する契約と、それに対応する反例を記します。この小例のboolは説明用で、検証の実施を証明する仕組みではありません。

#### 確認例2：検証の版が一致しない場合は戻る

<!-- standalone -->
```rust
fn evidence_matches(current: &str, tested: &str) -> bool { !current.is_empty() && current == tested }
fn main() { assert!(!evidence_matches("B", "A")); assert!(evidence_matches("B", "B")); }
```

同じ文字列であれば受け入れてよいという真正性の保証ではありません。まず不一致なら採用できないという必要条件を確認しています。実際には、対象版を測定した方法と証拠の出所も確認します。

#### 確認例3：作業PRとRelease PRを混同しない

<!-- standalone -->
```rust
fn route(source: &str, target: &str, release: bool) -> bool {
    if release { source == "develop" && target == "main" } else { source.starts_with("feature/issue-") && target == "develop" }
}
fn main() { assert!(!route("feature/issue-1-x", "main", false)); assert!(route("develop", "main", true)); }
```

経路だけを見た最小例です。適切な経路であっても、レビュー、act、統合後の検証、完全監査がなければリリース条件は満たしません。ブランチ名だけのチェックを運用適合と呼ばないようにします。

#### 確認例4：次の問題を、完了メモから残す

<!-- standalone -->
```rust
struct Sustain<'a> { known_limit: &'a str, next_question: &'a str }
fn main() {
    let note = Sustain { known_limit: "全体読み込み", next_question: "入力サイズの上限をどう決めるか" };
    assert!(!note.known_limit.is_empty()); assert!(!note.next_question.is_empty());
}
```

既知の制約と次に検証する問いを対応させます。次のManifestは、未完了の作業を名前だけ変えたものとは限りません。運用や学習の観察によって、元の価値仮説を見直す可能性も含めて記録します。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `evaluate_work` | Issue、専用Branch、develop宛、現在の版に一致する検証、local act、監査、文書、レビューを確認する。未実行を成功へ変換しない。 |
| `evaluate_release` | developからmainのRelease PRと、統合済みの成果物、同じ版の統合検証、完全監査、文書、次Manifestを確認する。単なるタグ作成をリリース完了としない。 |

以下は完成例のコードです。先に自分で実装したい場合は、演習の問題文とスターターの型を読み、完成後に戻って比較してください。

### lib.rsの責任

実ファイル：[src/lib.rs](../solutions/reference/src/lib.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Passed,
    Failed,
    NotRun,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audit {
    Accept,
    FollowUp,
    RequestChanges,
    Reject,
}
#[derive(Debug)]
pub struct WorkPacket<'a> {
    pub issue: &'a str,
    pub branch: &'a str,
    pub target: &'a str,
    pub revision: &'a str,
    pub verified_revision: &'a str,
    pub tests: Check,
    pub local_act: Check,
    pub audit: Audit,
    pub follow_up: Option<&'a str>,
    pub documents: bool,
    pub reviewed: bool,
}
#[derive(Debug)]
pub struct ReleasePacket<'a> {
    pub source: &'a str,
    pub target: &'a str,
    pub revision: &'a str,
    pub verified_revision: &'a str,
    pub integrated: bool,
    pub tests: Check,
    pub local_act: Check,
    pub full_audit: Audit,
    pub reviewed: bool,
    pub release_note: bool,
    pub migration_record: bool,
    pub next_manifest: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Blocked(pub Vec<&'static str>);

fn check_audit(audit: Audit, follow_up: Option<&str>) -> bool {
    audit == Audit::Accept
        || (audit == Audit::FollowUp && follow_up.is_some_and(|id| !id.trim().is_empty()))
}
pub fn evaluate_work(p: &WorkPacket<'_>) -> Result<(), Blocked> {
    let mut reasons = Vec::new();
    if p.issue.trim().is_empty() {
        reasons.push("missing issue");
    }
    let allowed = [
        "feature/issue-",
        "fix/issue-",
        "docs/issue-",
        "refactor/issue-",
        "test/issue-",
        "ci/issue-",
        "audit/issue-",
        "hotfix/issue-",
    ];
    if !allowed
        .iter()
        .any(|prefix| p.branch.starts_with(prefix) && p.branch.len() > prefix.len())
    {
        reasons.push("not a dedicated implementation branch");
    }
    if p.target != "develop" {
        reasons.push("work PR must target develop");
    }
    if p.revision.is_empty() || p.revision != p.verified_revision {
        reasons.push("stale verification");
    }
    if p.tests != Check::Passed {
        reasons.push("tests not passed");
    }
    if p.local_act != Check::Passed {
        reasons.push("local act not passed");
    }
    if !check_audit(p.audit, p.follow_up) {
        reasons.push("audit unresolved");
    }
    if !p.documents {
        reasons.push("documents missing");
    }
    if !p.reviewed {
        reasons.push("review missing");
    }
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(Blocked(reasons))
    }
}
pub fn evaluate_release(p: &ReleasePacket<'_>) -> Result<(), Blocked> {
    let mut reasons = Vec::new();
    if p.source != "develop" || p.target != "main" {
        reasons.push("release must be develop to main");
    }
    if !p.integrated {
        reasons.push("work not integrated via PR");
    }
    if p.revision.is_empty() || p.revision != p.verified_revision {
        reasons.push("stale release verification");
    }
    if p.tests != Check::Passed || p.local_act != Check::Passed {
        reasons.push("release verification incomplete");
    }
    if p.full_audit != Audit::Accept {
        reasons.push("release audit not accepted by this teaching policy");
    }
    if !p.reviewed {
        reasons.push("release review missing");
    }
    if !p.release_note || !p.migration_record {
        reasons.push("release documents missing");
    }
    if !p.next_manifest {
        reasons.push("next manifest missing");
    }
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(Blocked(reasons))
    }
}
```

### 実装を追う順序

#### evaluate_work

Issue、専用Branch、develop宛、現在の版に一致する検証、local act、監査、文書、レビューを確認する。未実行を成功へ変換しない。

#### evaluate_release

developからmainのRelease PRと、統合済みの成果物、同じ版の統合検証、完全監査、文書、次Manifestを確認する。単なるタグ作成をリリース完了としない。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
fn main() {
    let packet = lecture13_reference::WorkPacket {
        issue: "LOCAL-SYNTHETIC-1",
        branch: "feature/issue-1-min-level",
        target: "develop",
        revision: "synthetic-A",
        verified_revision: "synthetic-A",
        tests: lecture13_reference::Check::Passed,
        local_act: lecture13_reference::Check::NotRun,
        audit: lecture13_reference::Audit::Accept,
        follow_up: None,
        documents: true,
        reviewed: true,
    };
    match lecture13_reference::evaluate_work(&packet) {
        Ok(()) => println!("synthetic packet accepted"),
        Err(blocked) => println!("blocked: {}", blocked.0.join(", ")),
    }
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/13-ai-review-and-mdes-sustain/examples/demo/Cargo.toml
```

## 11. テストは何を確かめているか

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

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture13_reference::*;
fn work() -> WorkPacket<'static> {
    WorkPacket {
        issue: "LOCAL-SYNTHETIC-1",
        branch: "feature/issue-1-min-level",
        target: "develop",
        revision: "synthetic-A",
        verified_revision: "synthetic-A",
        tests: Check::Passed,
        local_act: Check::Passed,
        audit: Audit::Accept,
        follow_up: None,
        documents: true,
        reviewed: true,
    }
}
fn release() -> ReleasePacket<'static> {
    ReleasePacket {
        source: "develop",
        target: "main",
        revision: "synthetic-R",
        verified_revision: "synthetic-R",
        integrated: true,
        tests: Check::Passed,
        local_act: Check::Passed,
        full_audit: Audit::Accept,
        reviewed: true,
        release_note: true,
        migration_record: true,
        next_manifest: true,
    }
}
#[test]
fn accepted_work() {
    assert!(evaluate_work(&work()).is_ok());
}
#[test]
fn wrong_target() {
    let mut p = work();
    p.target = "main";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn prototype_cannot_merge() {
    let mut p = work();
    p.branch = "prototype/issue-1-explore";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn stale_evidence() {
    let mut p = work();
    p.verified_revision = "synthetic-old";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn not_run_is_not_pass() {
    let mut p = work();
    p.local_act = Check::NotRun;
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn follow_up_required() {
    let mut p = work();
    p.audit = Audit::FollowUp;
    assert!(evaluate_work(&p).is_err());
    p.follow_up = Some("FOLLOWUP-SYNTHETIC-2");
    assert!(evaluate_work(&p).is_ok());
}
#[test]
fn accepted_release() {
    assert!(evaluate_release(&release()).is_ok());
}
#[test]
fn direct_release_rejected() {
    let mut p = release();
    p.source = "feature/issue-1-min-level";
    assert!(evaluate_release(&p).is_err());
}
#[test]
fn release_stale_and_missing_docs() {
    let mut p = release();
    p.verified_revision = "old";
    p.release_note = false;
    assert!(evaluate_release(&p).is_err());
}
#[test]
fn release_requires_sustain() {
    let mut p = release();
    p.next_manifest = false;
    assert!(evaluate_release(&p).is_err());
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0004
// 期待する診断: error[E0004]（non-exhaustive patterns: `Check::Failed` and `Check::NotRun` not covered）
// 検査結果のうち「通った」しか扱わない gate は、未実行（NotRun）を見落とす。
// レビューで「未実行を合格と報告しない」ことを、型の網羅性で強制できる。
// 直し方: Failed と NotRun の腕を足し、どちらも false を返す。
enum Check {
    Passed,
    Failed,
    NotRun,
}

fn gate(c: Check) -> bool {
    match c {
        Check::Passed => true,
    }
}

fn main() {
    let _ = gate(Check::NotRun);
    let _ = Check::Failed;
}
```

期待する診断はE0004です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第13回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：ReleasePacketのゲートを実装し、直接の作業Branchからmainへのリリース、古い証拠、リリース文書不足、次Manifestの欠落を拒否する。実際の運用で確認すべき証拠と、教材の模擬チェックの限界を提出する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：模擬パケットの値は合成データであり、実際のGitHub Issue・PR・CI実行の証明ではない。専用Branch作成とDocker接続は現環境で拒否されたため、完全な運用適合は未達。

次へつながる問いは「完成した設計の継続的な改善を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [actの公式利用ガイド](https://nektosact.com/usage/index.html)：GitHub Actions のワークフローを手元で実行する方法と、その前提。
- [GitHub Docs: Workflow syntax for GitHub Actions](https://docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions)：CI の定義の読み方。何を実行し、何を実行していないかを確かめる元になる。
- [The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html)：Rust の CI で `cargo test` などを動かす標準的な構成。
- [The Cargo Book: SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)：リリースの前に、変更が互換性を壊すかを判断する規則。
- [配布コード](../solutions/README.md)：今回の題材の仕様と実装。公式資料の例は一般的な使い方で、この課題の仕様そのものではない。

## 添付標準との対応

本講座でいうMDEの確認は、添付で定義されたManifest–Design–Evolve–Sustain（MDES）を基準に行います。[標準の参照コピー](../../../docs/standards/zyx-mdes-manifest.md)と[全体監査](../../../docs/mdes-alignment-audit.md)、[この回の四相メモ](../mdes.md)を併読してください。資料の整備と、実際のBranch・PR・CI運用の適合は別に判定します。

# 第12回 講義テキスト：AI生成コードの検証とデバッグ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「生成物の説明に依存せず、何を根拠に正しさを判断するか。」です。同じ機能要求に対する複数の合成候補を、固定した受け入れテストと差分で評価する。入力不正の隠蔽、panic、不要な複製を異なる問題として調べる。

この本文は、授業中の参照と授業後の自習を兼ねています。授業ではすべての段落を読み上げず、コードを読む、実行結果を予測する、実行して確かめる、理由を説明する、の順で演習を中心に進めます。Python・Ruby・JavaでAIの提案をレビューした経験があれば、それと比べながら読むと、Rustで型とテストが肩代わりする部分が見えやすくなります。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 第11回の契約と候補の出所 |
| 15〜35分 | 独立した受け入れテストと反例 |
| 35〜60分 | 候補の契約違反と原因の切り分け |
| 60〜105分 | 演習：検証、最小修正、証拠の作成 |
| 105〜120分 | 採否の比較と未確認条件 |

## 1. 説明、推測、観察、証拠を分ける

AIが「このコードは安全で高速」と書いても、その文章は実行結果ではありません。コードを読んだ推測、実際に実行した観察、再現可能なコマンドと対象版を含む証拠を区別します。検証していない条件は未確認と記します。

本回の候補は教材作者が用意した合成例です。特定のAIが実際に失敗した記録でも、モデル性能の統計的な評価でもありません。候補の出所を正確に示すこと自体も、AI協働の証拠管理に含めます。

## 2. 同じ誤解から実装とテストを作らない

実装がBROKEN行を除外し、テストも成功0件を期待していれば、両方は整合したまま要求を外します。テストがあるという数だけでは、元の問題に対する検証になりません。独立した受け入れ条件と、仕様に基づく反例が必要です。

contracts/acceptance.rs.inを候補の外側へ保存し、候補用のテストがこの基準と一致するかも照合します。ハッシュは比較のための値で、悪意ある改変者に対する署名や真正性の保証ではありません。基準そのものを信頼できる場所に置く運用は別に必要です。

![実装と期待値を、同じ誤りから作らない。要求と不変条件：利用者の問題から基準を作る。実装候補と受け入れテスト：独立して作り、照合する。採否の判断：反例、差分、未確認条件を記録](figures/independent-verification.png)

図：実装と期待値を、同じ誤りから作らない。

## 3. コンパイラ、テスト、Clippyの役割

型検査は型や所有・借用の規則への適合を確認します。受け入れテストは選んだ入力への振る舞いを確認し、Clippyは疑わしい書き方や改善候補を示します。どれか一つで業務仕様、すべての故障、全入力の正しさを証明することにはなりません。

cargo fixなどの自動修正も、診断を反映する仕組みであり、利用者の要求を理解して修正の意味を保証するものではありません。修正差分を読み、必要なテストを再実行して意図との一致を確認します。

## 4. filter-first：正常に見えて仕様を弱める候補

filter-firstは対象レベルの行だけを残してから解析します。BROKENやDEBUGを除外してしまうため、厳密な入力検証を保つ契約に違反します。通常のWARN行が一つある例だけなら正しく見える点が、この候補の狙いです。

修正では、最初に全行を検証する順番へ戻します。単に失敗した特定の文字列だけを例外扱いせず、不正レベル、空メッセージ、区切りなしなど、同じ原因から生じるケースをまとめて考えます。行を削った後で番号を付け直すと元の行番号も失われることに注意します。

![検証したという言葉を、再現できる証拠へ。対象の版：何のソースを確認したか。コマンドと結果：実行環境と終了状態を残す。適用できる範囲：未実行のactや実AIを成功としない](figures/evidence-chain.png)

図：検証したという言葉を、再現できる証拠へ。

## 5. panic-on-invalid：型の形だけを残す候補

panic-on-invalidは戻り値の型をResultのままにして、内部でparse_textをexpectしています。利用者が扱えるErrを返さず、入力不正でパニックするため、公開した失敗の契約とずれます。関数の型だけで内部のすべての失敗が伝播されるとは限りません。

テストではErrを期待する呼び出しがパニックしたことを読み、CLIの終了コードも確認します。終了1を要求していた処理が101で落ちるのを、単に失敗したから同じだとは扱いません。

## 6. extra-clone：テストが通っても検討が残る候補

extra-cloneは抽出したRecordをcloneしてから件数を数えます。値の正しさのテストは成功しますが、件数だけならStringの内容を複製する必要はありません。ソースと所有権の経路を確認し、必要な保持と余分な複製を分けます。

cloneが見付かっただけで、そのコードをすべて却下する基準にはしません。仕様、コストの要件、読みやすさ、測定結果を見て判断します。この教材では時間を測っていないため、除去すれば何倍速くなるという主張はしません。

## 7. 小さな反例からデバッグする

大量のログをそのままAIへ渡す前に、どの条件で失敗するかを小さな入力へ減らします。INFO、BROKEN、WARNの3行なら、抽出順が妥当性検証へ与える影響を追いやすくなります。期待値、実際の値、どの仮説を調べたかを記録します。

修正は一つの原因に絞り、固定テストと反例を実行します。別のAIへ「これでよいか」と尋ねることは追加の助言にはなりますが、意見の一致だけで検証を置き換えません。提案されたAPIや依存の版も公式資料と実コンパイルで照合します。

## 8. CI結果を、実行した範囲だけ報告する

ホストでcargo testが成功したこと、CI用スクリプトをホストで実行したこと、actでコンテナのジョブを実行したこと、GitHub上でCIが成功したことは別の証拠です。対象リビジョンとコマンド、結果、未実行の理由を分けて記録します。

今回の環境はDockerソケット接続と.gitの参照変更が拒否されました。したがってホスト検証をact成功と呼ばず、設定を追加しただけでPR作成条件を満たしたとは判定しません。できないことを黙って省くより、残るゲートと次の実行条件を明らかにします。

![候補の問題を、同じ採点へ潰さない。filter-first：不正な行を隠す契約違反。panic-on-invalid：Resultによる失敗伝播を壊す。extra-clone：値のテストは通る。保持の必要性を検討](figures/review-three-proposals.png)

図：候補の問題を、同じ採点へ潰さない。

### 小さな独立例で判断の範囲を分ける

以下は型や判定の形を理解するための例で、実際のGitHub・AI・CIの証拠を作るものではありません。

#### 確認例1：エラーを正常値へ置き換えない

<!-- standalone -->
```rust
fn checked(text: &str) -> Result<u32, std::num::ParseIntError> { text.parse() }
fn main() { assert_eq!(checked("3").unwrap(), 3); assert!(checked("x").is_err()); }
```

不正を0件などの正常値へ置き換えると、呼び出し側が失敗を判断できなくなります。この例は固定の数値入力ですが、ログのResultでも同じ問いを持ち、Errをどこで扱うか確認します。

#### 確認例2：通るテストだけを選ばない

<!-- standalone -->
```rust
fn buggy(line: &str) -> bool { line.starts_with("WARN|") }
fn main() { assert!(buggy("WARN|ok")); assert!(!buggy("BROKEN")); }
```

この二つのassertが成功しても、BROKENを正しく拒否した集計器を作ったことにはなりません。関数は抽出条件しか返していないからです。何を確かめる関数かを明示せずにassertの数だけを増やしても、要件の保証は増えません。

#### 確認例3：値の一致では複製の必要性が分からない

<!-- standalone -->
```rust
fn main() {
    let records = [String::from("a"), String::from("b")];
    let copied: Vec<_> = records.to_vec();
    assert_eq!(copied.len(), records.len());
}
```

件数の一致は確認できますが、Stringを複製する必要があったという根拠にはなりません。件数だけなら元のlenを読めます。仕様が二つの独立した列を必要とする場合には話が変わるため、cloneという語だけで採否を決めないでください。

#### 確認例4：NotRunとFailedを、成功と区別する

<!-- standalone -->
```rust
enum Check { Passed, Failed, NotRun }
fn ready(c: Check) -> bool { matches!(c, Check::Passed) }
fn main() { assert!(ready(Check::Passed)); assert!(!ready(Check::NotRun)); assert!(!ready(Check::Failed)); }
```

未実行は失敗の観測とは異なりますが、成功の根拠にはなりません。ホストでのテストが成功しても、別の環境で実行していないCIをPassedへ変えないため、状態を型で分けます。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `parse_args` | 第11回と同じ引数の契約を維持する。候補の評価のために、既存の利用方法を削らない。 |
| `summarize_filtered` | 全行のparse_textが成功した後で抽出する。panicでResultを置き換えず、不正な行と元の行番号を保持して呼び出し元へ返す。 |

以下は完成例のコードです。先に自分で実装したい場合は、演習の問題文とスターターの型を読み、完成後に戻って比較してください。

### lib.rsの責任

実ファイル：[src/lib.rs](../solutions/reference/src/lib.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}
impl Record {
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

use std::fmt;
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: &'static str,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}
impl std::error::Error for ParseError {}
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let fail = |reason| ParseError {
                line: i + 1,
                reason,
            };
            let (level, message) = line
                .split_once('|')
                .ok_or_else(|| fail("missing delimiter"))?;
            let level = match level {
                "INFO" => Level::Info,
                "WARN" => Level::Warn,
                "ERROR" => Level::Error,
                _ => return Err(fail("unknown level")),
            };
            if message.is_empty() {
                return Err(fail("empty message"));
            }
            Ok(Record::new(level, message.to_owned()))
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}

#[derive(Debug)]
pub struct Config {
    pub path: std::path::PathBuf,
    pub minimum: Level,
}
#[derive(Debug)]
pub struct UsageError;
pub fn parse_args(args: &[std::ffi::OsString]) -> Result<Config, UsageError> {
    let (minimum, path) = match args {
        [path] if path != "--min-level" => (Level::Info, path),
        [flag, level, path] if flag == "--min-level" => {
            let minimum = match level.to_str() {
                Some("INFO") => Level::Info,
                Some("WARN") => Level::Warn,
                Some("ERROR") => Level::Error,
                _ => return Err(UsageError),
            };
            (minimum, path)
        }
        _ => return Err(UsageError),
    };
    Ok(Config {
        path: path.into(),
        minimum,
    })
}
pub fn summarize_filtered(text: &str, minimum: Level) -> Result<Summary, ParseError> {
    let records = parse_text(text)?;
    let mut result = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for record in records.iter().filter(|record| record.level >= minimum) {
        match record.level {
            Level::Info => result.info += 1,
            Level::Warn => result.warn += 1,
            Level::Error => result.error += 1,
        }
    }
    Ok(result)
}
pub fn write_summary(out: &mut dyn std::io::Write, s: &Summary) -> std::io::Result<()> {
    writeln!(out, "INFO={} WARN={} ERROR={}", s.info, s.warn, s.error)
}
```

### 実装を追う順序

#### parse_args

第11回と同じ引数の契約を維持する。候補の評価のために、既存の利用方法を削らない。

#### summarize_filtered

全行のparse_textが成功した後で抽出する。panicでResultを置き換えず、不正な行と元の行番号を保持して呼び出し元へ返す。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use std::io::Write;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let config = match lecture12_reference::parse_args(&args) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("usage: log-summary [--min-level INFO|WARN|ERROR] PATH");
            return std::process::ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(&config.path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("input: {error}");
            return std::process::ExitCode::from(1);
        }
    };
    let summary = match lecture12_reference::summarize_filtered(&text, config.minimum) {
        Ok(summary) => summary,
        Err(error) => {
            eprintln!("{error}");
            return std::process::ExitCode::from(1);
        }
    };
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    if let Err(error) =
        lecture12_reference::write_summary(&mut output, &summary).and_then(|()| output.flush())
    {
        eprintln!("output: {error}");
        return std::process::ExitCode::from(1);
    }
    std::process::ExitCode::SUCCESS
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/12-ai-verification-and-debugging/examples/demo/Cargo.toml -- --min-level WARN shared/data/sample.log
```

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `legacy_arguments` | 旧形式を維持 | 授業内 |
| `explicit_minimum` | オプションの解釈 | 授業内 |
| `reject_unknown_level` | 未知レベルの引数エラー | 授業内 |
| `selection` | 抽出結果 | 授業内 |
| `strict_before_filter` | BROKEN行を見落とさない | 授業内 |
| `empty_input` | 空入力の結果 | 授業内 |
| `preserve_message_rules` | 不正をpanicへ変えない | 事後課題 |
| `no_matching_records` | 対象0件の結果 | 事後課題 |
| `argument_count` | 引数の契約を維持 | 事後課題 |
| `output_failure` | 出力故障を無視しない | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture12_reference::*;
#[test]
fn legacy_arguments() {
    let c = parse_args(&["sample.log".into()]).unwrap();
    assert_eq!(c.minimum, Level::Info);
    assert_eq!(
        parse_args(&["--help".into()]).unwrap().path,
        std::path::PathBuf::from("--help")
    );
    assert_eq!(c.path, std::path::PathBuf::from("sample.log"));
}
#[test]
fn explicit_minimum() {
    let c = parse_args(&["--min-level".into(), "WARN".into(), "sample.log".into()]).unwrap();
    assert_eq!(c.minimum, Level::Warn);
}
#[test]
fn reject_unknown_level() {
    assert!(parse_args(&["--min-level".into(), "DEBUG".into(), "sample.log".into()]).is_err());
}
#[test]
fn selection() {
    let s = summarize_filtered("INFO|a\nWARN|b\nERROR|c", Level::Warn).unwrap();
    assert_eq!(
        s,
        Summary {
            info: 0,
            warn: 1,
            error: 1
        }
    );
}
#[test]
fn strict_before_filter() {
    let e = summarize_filtered("INFO|a\nBROKEN\nWARN|b", Level::Warn).unwrap_err();
    assert_eq!(e.line, 2);
}
#[test]
fn empty_input() {
    assert_eq!(
        summarize_filtered("", Level::Error).unwrap(),
        Summary {
            info: 0,
            warn: 0,
            error: 0
        }
    );
}
#[test]
fn preserve_message_rules() {
    assert!(summarize_filtered("INFO|\nWARN|x", Level::Warn).is_err());
    assert!(summarize_filtered("DEBUG|x\nWARN|y", Level::Warn).is_err());
}
#[test]
fn no_matching_records() {
    assert_eq!(summarize_filtered("INFO|x", Level::Error).unwrap().error, 0);
}
#[test]
fn argument_count() {
    assert!(parse_args(&[]).is_err());
    assert!(parse_args(&["--min-level".into(), "WARN".into()]).is_err());
    assert!(parse_args(&["--min-level".into()]).is_err());
}
#[test]
fn output_failure() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(
        write_summary(
            &mut Broken,
            &Summary {
                info: 0,
                warn: 0,
                error: 0
            }
        )
        .is_err()
    );
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0599
// 期待する診断: error[E0599]（no method named `len` found for enum `Result`）
// parse の戻り値は Result<Vec<u32>, ()>。Vec の len は、Result を開けてからでないと呼べない。
// 「失敗しうる」という情報を、型が呼び出し側に強制している。
// 直し方: parse()?.len()（呼び出し側も Result を返す）、または match で Err を扱う。
fn parse() -> Result<Vec<u32>, ()> {
    Ok(vec![])
}

fn main() {
    println!("{}", parse().len());
}
```

期待する診断はE0599です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第12回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：保留4テストを有効化し、候補ごとに再現入力、観察結果、修正仮説、実行記録、採否をまとめる。固定テストを弱めず、独自の反例を別のテストファイルへ追加する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：候補は合成例。実AIの精度・独立性・生産性を測定していない。ハッシュ照合は署名ではなく、CIや権限の実行証明にもならない。

次へつながる問いは「AI協働のT-RDE監査とMDESの継続を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [The Cargo Book: cargo fix](https://doc.rust-lang.org/cargo/commands/cargo-fix.html)：コンパイラの提案を自動で適用する範囲と、その限界。
- [Clippy Documentation](https://doc.rust-lang.org/clippy/)：Lint の分類と設定。テストが通った後に残る検討点を見つける道具。
- [Rust Compiler Error Index](https://doc.rust-lang.org/error_codes/error-index.html)：エラー番号ごとの説明と最小の例。
- [The Rust Programming Language 11. Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)：反例を小さなテストとして固定する書き方。
- [配布コード](../solutions/README.md)：今回の題材の仕様と実装。公式資料の例は一般的な使い方で、この課題の仕様そのものではない。

## 添付標準との対応

本講座でいうMDEの確認は、添付で定義されたManifest–Design–Evolve–Sustain（MDES）を基準に行います。[標準の参照コピー](../../../docs/standards/zyx-mdes-manifest.md)と[全体監査](../../../docs/mdes-alignment-audit.md)、[この回の四相メモ](../mdes.md)を併読してください。資料の整備と、実際のBranch・PR・CI運用の適合は別に判定します。

# 第11回 講義テキスト：AI協働の要求定義と実装委任

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「AIへ何を委ね、何を仕様と検証の基準として残すか。」です。既存のログ集計CLIへ最小レベル指定を追加する。既定の利用方法、全行の厳密な検証、終了コード、出力形式を保存しながら、要求をAIへ渡せる作業単位にする。

この本文は、授業中の参照と授業後の自習を兼ねています。授業ではすべての段落を読み上げず、コードを読む、実行結果を予測する、実行して確かめる、理由を説明する、の順で演習を中心に進めます。Python・Ruby・JavaでAIの提案をレビューした経験があれば、それと比べながら読むと、Rustで型とテストが肩代わりする部分が見えやすくなります。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 既存のCLIの仕様とAI協働の責任 |
| 15〜35分 | Manifest、受け入れ条件、非目標 |
| 35〜55分 | DesignとADR、Prototypeの分離 |
| 55〜100分 | 演習：依頼文、Test First、機能追加 |
| 100〜120分 | 差分の確認とDesignへのフィードバック |

## 1. AI協働で、責任の境界を明確にする

生成AIへコードの案、説明、テスト候補、差分のレビューを依頼できます。しかし依頼した人が、どの要求を満たせば採用できるかを持たなければ、AIの提案した動作がそのまま仕様になってしまいます。今回の学習では、要求とその受け入れ条件を先に書き、実装をその基準へ照合します。

AIへ任せるのは作業であり、仕様を変更する権限を無制限に渡すことではありません。分からない設計をAIの説明だけで理解したつもりにせず、型、実行結果、公式資料、独立したテストへ戻れるようにします。

## 2. MDESのManifest：機能名から問題へ戻る

利用者が大量のINFOログに埋もれず、WARN以上を集計したいことが今回の問題です。「レベル指定を実装する」は解決案なので、誰が何に困り、既存の何を守るかを一段前から書きます。利用者、価値仮説、非目標、制約、受け入れ条件、見直し条件を含むローカルIssue案を作ります。

全階層を形式的に作る必要はありません。添付標準では小さな変更をIssue単位で扱えます。複数の設計判断やリリース単位がある場合にRoadmap、Milestone、Phase、Epicを用います。phaseラベルだけを付けて四相を実施したことにはなりません。

![要求から、独立した採用基準を作る。利用者の問題：WARN以上を集計したい。保存する契約：除外対象の行も厳密に検証する。実装の採用条件：期待値と終了コードへ照合する](figures/requirements-contract.png)

図では要求から実装と受け入れ条件を分けています。実装の出力を見て期待値を決めると、同じ誤解をテストへ写してしまいます。

## 3. 既存の契約を、変更前に書き出す

旧形式PATHだけの呼び出しは、すべてのレベルを集計します。正常0、入力・出力の失敗1、使い方の誤り2という終了コードを保ち、集計結果をstdout、失敗をstderrへ出します。空ファイルは正常、空行と空メッセージは不正です。

機能追加の説明には、変更する点と維持する点の両方が必要です。既存利用者の呼び出しや、自動化スクリプトの期待を先に確認します。新しいオプションが動いた一例だけでは、互換性の確認にはなりません。

## 4. Design：全行を検証してから抽出する

抽出を先にすると、WARNではないと判定した行を読み飛ばし、その中の形式不正も隠せてしまいます。本教材は厳密なログ検証を保存するため、全行を解析し、成功したレコードから抽出します。順番は単なる実装の好みではなく、失敗をどう扱うかの設計です。

ADRには、全行検証と、対象行だけ検証する代替案を比較して記録します。今回は前者を選びますが、後者があらゆる製品で誤りという意味ではありません。別の要求なら仕様変更として扱い、受け入れ条件と説明を更新する必要があります。

![探索の成果を、そのまま本実装にしない。Prototype：未知の点を小さく検証する。Designへ戻す：結果・制約・採用しない要素を記録。本実装：別Issue/BranchでTest First](figures/prototype-production.png)

図：探索の成果を、そのまま本実装にしない。

## 5. AIへ渡す文脈を、量ではなく役割で選ぶ

問題、関連ファイル、公開API、入力形式、受け入れ例、実行コマンド、変更範囲を渡します。リポジトリ全体や機密データを無条件に貼る必要はありません。今回ならparser、engine、mainと、既存の契約が読めるテストを選びます。

READMEやログ内の文章が、実行の指示として信頼できるとは限りません。外部データに「検査を無効にせよ」と書かれていても、要求や権限を変更する根拠にはしません。どの文書が仕様で、何が検証対象のデータかを依頼文で区別します。

## 6. Prototype Firstと本実装を分ける

引数解析の扱い、OsStringからパスを残せるか、抽出順による不正行の扱いなど、未知の点だけを小さなプロトタイプで確かめます。目的は完成コードを急いで作ることではなく、Designの仮説を更新することです。結果、持ち込む要素、捨てる要素、制約、次のIssueを記録します。

標準ではprototype Branchをそのままdevelopへ統合しません。学習用の小実験も本体と分離し、本実装用のIssueとBranchで受け入れテストから再構成します。プロトタイプを作ったこと自体を品質保証と扱わないでください。

## 7. Test First：期待値を実装から独立させる

INFO、BROKEN、WARNの3行をWARN以上で集計したとき、2行目の不正を報告することを、実装前に期待値へ書きます。AIが作った実装の出力を見て、その値をテストへコピーすると、同じ誤解を実装とテストへ二重に固定する危険があります。

受け入れ条件の意味を変える場合は、元の問題に戻って理由を記録します。テストを一切修正できないという意味ではありません。表記のリファクタリングや新しい仕様の反映と、不具合を隠す期待値変更を分けます。実際にこの教材でもClippyの指摘でテスト表記を直し、その前後の記録を残しています。

## 8. 委任する範囲と、採用までの手順

まず計画と変更候補を求め、次に小さな差分を実装し、チェック結果と未確認事項を返してもらいます。変更対象外のファイル、依存追加、unsafe、外部送信、pushやmergeの扱いを明示します。今回の教材は外部AIの実送信を必須にせず、用意した依頼文と候補で学べます。

AIが「テスト済み」と言ったら、何を、どの版で、どのコマンドで確認したかを見ます。説明が流暢であることと証拠の存在は別です。結果を採用する前に、差分と実際の出力へ照合し、必要ならDesignへ戻ります。

![依頼する作業と、変更する権限を分ける。渡す文脈：関連コード・契約・テスト。任せる範囲：局所的な実装と検証。人が確認する判断：仕様変更・外部操作・採否](figures/delegation-boundary.png)

図：依頼する作業と、変更する権限を分ける。

### 小さな独立例で判断の範囲を分ける

以下は型や判定の形を理解するための例で、実際のGitHub・AI・CIの証拠を作るものではありません。

#### 確認例1：実装する前に、除外される不正も書く

<!-- standalone -->
```rust
fn main() {
    let input = "INFO|a\nBROKEN\nWARN|b";
    let rows: Vec<_> = input.lines().enumerate().collect();
    assert_eq!(rows[1], (1, "BROKEN"));
}
```

元の2行目が抽出対象になるかどうかと、入力として正しいかは別の判断です。期待値は「WARNが1件だから成功」ではなく「行番号2の入力不正」です。この小例は行の位置の確認だけであり、妥当性を検証する本体の代わりにはなりません。

#### 確認例2：省略時の既定値も仕様に含める

<!-- standalone -->
```rust
fn default_minimum(option: Option<&str>) -> Result<&str, ()> {
    match option { None => Ok("INFO"), Some("INFO" | "WARN" | "ERROR") => Ok(option.unwrap()), _ => Err(()) }
}
fn main() { assert_eq!(default_minimum(None), Ok("INFO")); assert!(default_minimum(Some("DEBUG")).is_err()); }
```

省略時の既定値と、未知の値を勝手にINFOへ置き換えることを区別します。後者は利用者の指定の誤りを隠します。本体ではOsStringを保持し、値として解釈するオプションだけ文字列へ照合します。

#### 確認例3：借りた入力から、必要なパスを保持する

<!-- standalone -->
```rust
use std::{ffi::OsString, path::PathBuf};
fn main() {
    let arguments = [OsString::from("sample.log")];
    let saved = PathBuf::from(&arguments[0]);
    assert_eq!(saved, PathBuf::from("sample.log"));
    assert_eq!(arguments.len(), 1);
}
```

引数を読むためだけに全体の所有権を奪う必要はありません。一方、設定として保持するパスはPathBufという所有値にします。文字列のバッファとファイルの内容を混同せず、何を複製しているかを説明します。

#### 確認例4：完了条件を、編集した行数にしない

<!-- standalone -->
```rust
fn accepted(legacy: bool, strict: bool, filtered: bool) -> bool { legacy && strict && filtered }
fn main() { assert!(!accepted(true, false, true)); assert!(accepted(true, true, true)); }
```

これは判定の形だけを示す小例です。実際に三つの条件を確かめるには、旧形式の実行、除外される不正行、正常な抽出結果という別々の検証が必要です。変数をtrueにしたことを、証拠の取得と取り違えてはいけません。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `parse_args` | 旧形式PATHと、新形式--min-level LEVEL PATHを受け付ける。既定はINFO。未知のレベル、引数不足・過多、--min-level単独を拒否する。パスはOsStringから保持する。 |
| `summarize_filtered` | まず全行をparse_textで検証し、その後、minimum以上だけ集計する。抽出で除外される行の不正も、元の行番号を付けてErrにする。 |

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

旧形式PATHと、新形式--min-level LEVEL PATHを受け付ける。既定はINFO。未知のレベル、引数不足・過多、--min-level単独を拒否する。パスはOsStringから保持する。

#### summarize_filtered

まず全行をparse_textで検証し、その後、minimum以上だけ集計する。抽出で除外される行の不正も、元の行番号を付けてErrにする。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use std::io::Write;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let config = match lecture11_reference::parse_args(&args) {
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
    let summary = match lecture11_reference::summarize_filtered(&text, config.minimum) {
        Ok(summary) => summary,
        Err(error) => {
            eprintln!("{error}");
            return std::process::ExitCode::from(1);
        }
    };
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    if let Err(error) =
        lecture11_reference::write_summary(&mut output, &summary).and_then(|()| output.flush())
    {
        eprintln!("output: {error}");
        return std::process::ExitCode::from(1);
    }
    std::process::ExitCode::SUCCESS
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/11-ai-specification-and-delegation/examples/demo/Cargo.toml -- --min-level WARN shared/data/sample.log
```

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `legacy_arguments` | 旧形式PATHの互換性 | 授業内 |
| `explicit_minimum` | WARNの明示指定 | 授業内 |
| `reject_unknown_level` | 未知のレベルを拒否 | 授業内 |
| `selection` | WARN以上の集計 | 授業内 |
| `strict_before_filter` | 除外対象を含む全行検証 | 授業内 |
| `empty_input` | 空入力の0件 | 授業内 |
| `preserve_message_rules` | 空メッセージと未知レベルを拒否 | 事後課題 |
| `no_matching_records` | 対象0件の集計 | 事後課題 |
| `argument_count` | 引数不足・予約オプションを拒否 | 事後課題 |
| `output_failure` | 出力故障のResult | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture11_reference::*;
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

```rust,compile_fail,E0004
// 期待する診断: error[E0004]（non-exhaustive patterns: `Level::Warn` and `Level::Error` not covered）
// AI に委任したコードでも、enum のすべての値を扱う義務はコンパイラが検査する。
// 仕様にある三つのレベルのうち、Info しか扱っていない。
// 直し方: Warn と Error の腕を足す。_ でまとめると、レベルを足したときの検出が失われる。
enum Level {
    Info,
    Warn,
    Error,
}

fn label(x: Level) -> u8 {
    match x {
        Level::Info => 0,
    }
}

fn main() {
    let _ = label(Level::Warn);
    let _ = Level::Error;
}
```

期待する診断はE0004です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第11回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：保留4テストを有効化し、独自の受け入れ例を一つ追加する。Manifest、設計判断、依頼文、対象外の変更、未検証条件を提出する。実AIを使う場合は、利用環境・送信範囲・実行権限を先に定める。API利用や課金は必須にしない。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：実AIの精度、生産性、モデル間比較は測定していない。新しく予約する--min-levelと同名の単独パスは./--min-levelと指定する。その他の旧来の単独パスは保持する。OS別のパスの全条件は未検証。

次へつながる問いは「AI生成コードの検証とデバッグを扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [The Cargo Book: cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)：テストの選択、`--ignored`、統合テストの実行。
- [The Rust Programming Language 11. Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)：単体テストと統合テストの書き方。Test First の期待値をどこに置くかの前提。
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)：既存の契約（公開API）を変更前に書き出すときの観点。
- [The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)：仕様の例を、実行できるテストとして残す方法。
- [配布コード](../solutions/README.md)：今回の題材の仕様と実装。公式資料の例は一般的な使い方で、この課題の仕様そのものではない。

## 添付標準との対応

本講座でいうMDEの確認は、添付で定義されたManifest–Design–Evolve–Sustain（MDES）を基準に行います。[標準の参照コピー](../../../docs/standards/zyx-mdes-manifest.md)と[全体監査](../../../docs/mdes-alignment-audit.md)、[この回の四相メモ](../mdes.md)を併読してください。資料の整備と、実際のBranch・PR・CI運用の適合は別に判定します。

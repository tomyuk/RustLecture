# 第8回 講義テキスト：アプリケーション構成と品質保証

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「変更と検証を続けられるプロジェクトにするにはどうするか。」です。ログの解析・集計・入出力をモジュールへ分け、コマンドの入口から成功と失敗を確認する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 集計処理のレビュー |
| 15〜40分 | モジュール、公開範囲、crate、依存関係 |
| 40〜65分 | テストの配置、ドキュメント、整形、Clippy |
| 65〜105分 | 演習：プロジェクトの再構成と統合テスト |
| 105〜120分 | 品質確認と最終課題の要件確認 |

## 1. ファイル分割の前に、変更理由を分ける

一つのmainへ引数処理、読取、解析、集計、表示を全部書くと、入力形式を変えるだけでも多くの行を読み直す必要が生じます。モジュールは行数を均等にするためでなく、責任と公開範囲を表すために使います。

本教材はmodel、parser、engine、input、outputへ分けます。modelは意味のある型、parserは形式の検証、engineは件数計算、inputとoutputは外部との境界です。lib.rsはこれらを結ぶ公開入口とエラーの変換を持ちます。

## 2. module、crate、package、workspace

moduleはcrate内部の名前と公開範囲を整理する単位です。crateはコンパイルの単位で、src/lib.rsはライブラリcrate、src/main.rsは実行crateの入口です。packageはCargo.tomlで設定するまとまりで、workspaceは複数packageの管理などに使います。

ファイルが一つ増えるたびに新しいcrateができるわけではありません。本回の独立したpackageには、内部モジュールを持つライブラリと、薄い実行プログラムがあります。講座全体のルートにはCargo.tomlを置いていないため、対象のmanifestを指定します。

![入力から出力まで、責任の境界を読む。main / input：引数・読取・終了コード。parser / engine：妥当性検証と集計を分ける。output / Write：結果を出し、失敗も返す](figures/module-boundaries.png)

図：入力から出力まで、責任の境界を読む。

## 3. 公開しないものを決める

lib.rsのmod parserは、parserモジュールを内部で宣言します。外へ見せたいParseErrorはpub useで再公開し、外側の利用者に内部のファイル構成を意識させずに使える入口を作ります。engine::summarizeはpub(crate)なので、同じcrateの中からだけ使えます。

pubを増やせば便利になるとは限りません。外部へ公開した名前と型は利用者の依存になります。内部を変更する自由を残したいなら、必要な入口だけを公開します。一方でテストのためだけに内部をすべて公開する方法も避けます。

## 4. CLIは利用者との契約を持つ

このCLIはパスを一つだけ受け取ります。正常終了は0、読み取り・解析・出力の失敗は1、引数の数の不正は2です。集計結果は標準出力、説明すべき失敗は標準エラーへ書きます。利用者がパイプやスクリプトから扱う場合にも、この区別が役立ちます。

パスはargs_osで受け取り、OsStringからPathへ渡します。OS上のパスが必ずUTF-8と仮定しないためです。今回はオプション構文を実装しておらず、渡された一つの引数はそのままパスとして扱います。

![テストは異なる入口を確認する。公開関数のテスト：文字列入力と集計の契約。CLI統合テスト：終了コード・stdout・stderr。ドキュメントテスト：公開した使い方が動くか](figures/test-layers.png)

図：テストは異なる入口を確認する。

## 5. 純粋な計算のテストと、入口のテスト

summarize_textは文字列だけで呼べるので、空入力や不正形式をファイルなしで確認できます。CLIの統合テストでは、ビルドされた実行ファイルを別プロセスで起動し、終了コード、標準出力、標準エラーを確かめます。片方だけではもう片方の契約を確認しきれません。

CARGO_BIN_EXE_から始まる環境変数は、Cargoが統合テストのビルド時に提供します。外からcargo runをさらに起動するより、対象の実行物を直接起動して結果を見る形にします。作業ディレクトリに偶然fixtureがあることへ依存しないよう、manifestの位置からパスを作ります。

## 6. 単体・統合・ドキュメントテスト

単体テストは内部の小さな処理を確かめ、統合テストは公開APIや実行物の振る舞いを確かめます。ドキュメントテストは公開された使い方のコードをコンパイル・実行し、説明が実装とずれるのを検出します。

本例のlib.rs先頭にはsummarize_textを呼ぶドキュメント例があります。これは通常のcargo testで別に実行されるため、テスト結果には統合テスト10件とdoc-test1件が別々に出ます。「0 tests」の表示だけを見て、すべて確認できたと判断しないでください。

## 7. 出力の失敗を出口まで扱う

ファイル入力と解析が成功しても、出力先が閉じられているなどで書き込みが失敗することがあります。run_pathは書き込みのResultを返し、mainは明示的にflushの失敗も扱います。stdoutの正常表示だけを成功の条件へしないためです。

writer_failureのテストは、必ず失敗するWriteを使って本体の伝播を確認します。ただし実際のOSパイプや端末のすべての故障を再現したものではありません。どの境界の失敗を模擬したかを説明します。

## 8. 最終課題への品質確認

最終課題では、コードが短いことより、再現できる実行手順と失敗時の振る舞いを評価します。cargo fmtは表記、Clippyは疑わしい書き方、testは具体的な契約を確認します。相互に役割が違います。

本回のCLIは全体読取と固定の集計を行います。新しい形式や集計条件を足すとき、どのモジュールを変更するかを図で示し、公開入口の利用者へ何が変わるかを整理してください。ファイルを分けたことだけで責任が分離されたと採点しません。

![内部の構成と、公開する名前を分ける。内部module：parser / engine / input / output。lib.rsの公開入口：summarize_text / run_path。外部の利用者：内部ファイルへ直接依存しない](figures/public-api.png)

図：内部の構成と、公開する名前を分ける。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：モジュールは同じcrateの中でも隠せる

<!-- standalone -->
```rust
mod engine { pub(crate) fn count(input: &[u32]) -> usize { input.len() } }
pub fn summarize(input: &[u32]) -> usize { engine::count(input) }
fn main() { assert_eq!(summarize(&[1, 2]), 2); }
```

外に見せたい入口と、crateの内部で使う部品を分けています。engineを公開モジュールへ変えることは、単に別ファイルから呼ぶための必須操作ではありません。外部の利用者へその構成を約束したいかで公開範囲を決めます。

#### 確認例2：ReadとWriteの失敗を呼び出し元へ

<!-- standalone -->
```rust
use std::io::{Read, Write};
fn copy_text(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    output.write_all(text.as_bytes())
}
fn main() {
    let mut input = "記録".as_bytes();
    let mut output = Vec::new();
    copy_text(&mut input, &mut output).unwrap();
    assert_eq!(output, "記録".as_bytes());
}
```

小例は入出力の境界を差し替える考え方を示します。本教材のrun_pathはパスを受け取る入口を持ち、文字列から計算するsummarize_textも別に公開します。利用者に必要な入口を選ぶことと、内部のすべてを汎用化することは同じではありません。

#### 確認例3：利用者向けの入口で終了を区別する

<!-- standalone -->
```rust
fn exit_code(arguments: usize, success: bool) -> u8 {
    if arguments != 1 { 2 } else if success { 0 } else { 1 }
}
fn main() {
    assert_eq!(exit_code(0, false), 2);
    assert_eq!(exit_code(1, false), 1);
    assert_eq!(exit_code(1, true), 0);
}
```

この純粋な小例だけでは、本物のCLIがその終了コードを返すことまでは確認できません。統合テストで実行ファイルを起動し、stdoutとstderrも合わせて確かめます。内部関数のテストと外からの契約のテストを分ける理由です。

#### 確認例4：テスト専用の内部確認を置く

<!-- standalone -->
```rust
fn count(input: &[u32]) -> usize { input.len() }
#[cfg(test)]
mod tests { use super::count; #[test] fn empty() { assert_eq!(count(&[]), 0); } }
fn main() { assert_eq!(count(&[1]), 1); }
```

同じモジュールに置く単体テストは、非公開の処理も確認できます。外からの統合テストが必要とする公開入口とは役割が違います。テストのためだけに内部関数をpubへ変える前に、どの層から何を確認したいかを決めてください。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `summarize_text` | parserへ文字列を渡し、成功したレコードをengineへ渡す。ファイルへ依存しない入口を公開する。 |
| `run_path` | inputの読取、summarize_text、outputの書込を順に呼ぶ。解析前に成功メッセージを出力しない。 |

以下は完成例のコードです。先に自分で実装したい場合は、演習の問題文とスターターの型を読み、完成後に戻って比較してください。

### engine.rsの責任

実ファイル：[src/engine.rs](../solutions/reference/src/engine.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
use crate::{Level, Record};
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}
pub(crate) fn summarize(records: &[Record]) -> Summary {
    let mut s = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for r in records {
        match r.level {
            Level::Info => s.info += 1,
            Level::Warn => s.warn += 1,
            Level::Error => s.error += 1,
        }
    }
    s
}
```

### input.rsの責任

実ファイル：[src/input.rs](../solutions/reference/src/input.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
pub(crate) fn read(path: &std::path::Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}
```

### lib.rsの責任

実ファイル：[src/lib.rs](../solutions/reference/src/lib.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
//! 公開入口から集計する。
//!
//! ```
//! let summary = lecture08_reference::summarize_text("INFO|ok").unwrap();
//! assert_eq!(summary.info, 1);
//! ```
mod engine;
mod input;
mod model;
mod output;
mod parser;
pub use engine::Summary;
pub use model::{Level, Record};
pub use parser::ParseError;

use std::{fmt, io, path::Path};
#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    Parse(ParseError),
}
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for AppError {}
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ParseError> for AppError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}

pub fn summarize_text(text: &str) -> Result<Summary, ParseError> {
    Ok(engine::summarize(&parser::parse_text(text)?))
}
pub fn run_path(path: &Path, out: &mut dyn io::Write) -> Result<(), AppError> {
    let text = input::read(path)?;
    let summary = summarize_text(&text)?;
    output::write_summary(out, &summary)?;
    Ok(())
}
```

### model.rsの責任

実ファイル：[src/model.rs](../solutions/reference/src/model.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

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
```

### output.rsの責任

実ファイル：[src/output.rs](../solutions/reference/src/output.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
pub(crate) fn write_summary(
    out: &mut dyn std::io::Write,
    s: &crate::Summary,
) -> std::io::Result<()> {
    writeln!(out, "INFO={} WARN={} ERROR={}", s.info, s.warn, s.error)
}
```

### parser.rsの責任

実ファイル：[src/parser.rs](../solutions/reference/src/parser.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
use crate::{Level, Record};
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
```

### 実装を追う順序

#### summarize_text

parserへ文字列を渡し、成功したレコードをengineへ渡す。ファイルへ依存しない入口を公開する。

#### run_path

inputの読取、summarize_text、outputの書込を順に呼ぶ。解析前に成功メッセージを出力しない。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use std::io::Write;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: log-summary PATH");
        return std::process::ExitCode::from(2);
    }
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    match lecture08_reference::run_path(std::path::Path::new(&args[0]), &mut out) {
        Ok(()) => {
            if let Err(e) = out.flush() {
                eprintln!("output: {e}");
                return std::process::ExitCode::from(1);
            }
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(1)
        }
    }
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml -- shared/data/sample.log
```

第8回の実行には入力パスが一つ必要です。上の例は共通のサンプルを指定しています。パスを省略した場合の使用法の表示と終了2も、統合テストで別に確認します。

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `text_summary` | 文字列からの集計 | 授業内 |
| `empty_text` | 空文字列の集計 | 授業内 |
| `parse_failure` | 不正行の位置 | 授業内 |
| `cli_success` | CLIの正常出力と終了0 | 授業内 |
| `cli_bad_input` | 不正入力の終了1とstderr | 授業内 |
| `cli_usage` | 引数不足の終了2 | 授業内 |
| `missing_file` | ファイル不在の終了1 | 事後課題 |
| `too_many_args` | 引数過多の終了2 | 事後課題 |
| `writer_failure` | Writer失敗の伝播 | 事後課題 |
| `empty_file` | 空ファイルの0件出力 | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture08_reference::*;

#[test]
fn text_summary() {
    assert_eq!(summarize_text("INFO|a\nERROR|b").unwrap().error, 1);
}
#[test]
fn empty_text() {
    assert_eq!(summarize_text("").unwrap().info, 0);
}
#[test]
fn parse_failure() {
    assert_eq!(summarize_text("x").unwrap_err().line, 1);
}
fn command() -> std::process::Command {
    std::process::Command::new(env!("CARGO_BIN_EXE_lecture08-reference"))
}
#[test]
fn cli_success() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sample.log");
    let out = command().arg(file).output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"INFO=1 WARN=1 ERROR=1\n");
    assert!(out.stderr.is_empty());
}
#[test]
fn cli_bad_input() {
    let dir = TempDir::new();
    let path = dir.0.join("bad");
    std::fs::write(&path, "BAD|x").unwrap();
    let out = command().arg(path).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8(out.stderr).unwrap().contains("line 1"));
}
#[test]
fn cli_usage() {
    let out = command().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
#[test]
fn missing_file() {
    let dir = TempDir::new();
    let out = command().arg(dir.0.join("missing")).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}
#[test]
fn too_many_args() {
    let out = command().args(["one", "two"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
#[test]
fn writer_failure() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sample.log");
    assert!(matches!(run_path(&path, &mut Broken), Err(AppError::Io(_))));
}
#[test]
fn empty_file() {
    let dir = TempDir::new();
    let path = dir.0.join("empty");
    std::fs::write(&path, "").unwrap();
    let out = command().arg(path).output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"INFO=0 WARN=0 ERROR=0\n");
}

struct TempDir(std::path::PathBuf);
impl TempDir {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rustlecture-{}-{}-{}",
            std::process::id(),
            n,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0603
mod hidden{fn parse(){}} fn main(){hidden::parse();}
```

期待する診断はE0603です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第8回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは1件成功・5件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：missing_file、too_many_args、writer_failure、empty_fileを有効化し、READMEに実行方法、入力形式、終了コード、既知の制約を書く。最終課題の受け入れ条件に照らして不足を一つ補う。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：高度なオプション解析、巨大入力の逐次処理、配布バイナリの作成、OSごとの全条件の検証は含めない。

次へつながる問いは「並行処理と共有状態を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。

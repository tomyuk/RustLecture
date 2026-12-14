# 第5回 講義テキスト：エラー処理と入力境界

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「失敗を、呼び出し側が判断できる情報として渡すにはどうするか。」です。UTF-8ログを読み、最初の不正行で停止して、行番号と理由を返す。ファイル不在は解析不正と別の種類で保持する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。ソースを短くすることだけを目標にせず、値の持ち主、関数の契約、失敗を扱う場所を確認します。

### 授業の配分

![授業の配分の表](figures/tables/table-01.png)

[表のテキスト版](figures/tables/table-01.md)

## 1. 失敗を戻り値の一部として扱う

ファイルがない、区切りがない、未知のレベルがあるという問題は、呼び出し元が報告や再試行を判断したい失敗です。Result<T,E>は成功のTと失敗のEを型で区別します。例外が発生しないことを祈って通常値だけ返すのではなく、何が起こり得るかを入口へ表します。

一方、テストの期待値が違うようなプログラム上の不具合と、外部入力の不正は同じものではありません。すべてをpanicで止めるか、すべてを黙って無視するかの二択にはしません。

## 2. 入力形式の契約を先に決める

一行はLEVEL|messageです。レベルはINFO、WARN、ERRORの大文字だけを受け付けます。最初の | で分け、それより後の | はメッセージの一部です。空メッセージと空行は不正、空ファイルは0件の正常入力です。空白を勝手に削除せず、messageの内容を保持します。

テキストのlinesは通常のLFとCRLFを扱い、末尾の改行だけで余分な空レコードを作りません。ただし途中の空行は実在する行なのでエラーになります。CSV全般の引用符やエスケープを実装したわけではありません。

![入力の失敗を、発生した境界で区別する。パスから読む：read_to_string → io::Error。各行を解析する：parse_text → 行番号付きParseError。呼び出し元へ返す：LoadError::Io / LoadError::Parse](figures/input-boundary.png)

図：入力の失敗を、発生した境界で区別する。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 3. 独自エラー型に判断材料を持たせる

ParseErrorにはlineとreasonがあります。画面に出す文章だけへ潰すと、呼び出し側は行番号を文字列から再解析しなければなりません。構造化した情報を保持し、Displayで表示を決めることで、内部の判断と利用者向けの表現を分けます。

今回のreasonは固定の静的文字列です。未知のレベルの原文などをさらに記録したければ、所有するStringを持つエラーや種類を表すenumへ拡張できます。その場合、保存する個人情報やログ内容の必要性も考えます。

## 4. ?は失敗を無視せず、呼び出し元へ渡す

?はOkなら中の値を使い、Errなら必要な変換をして現在の関数から返す構文です。エラーを表示して続行する命令ではありません。どの関数が早期に終わるかを、関数の境界と一緒に読んでください。

load_recordsではread_to_stringとparse_textという異なる失敗源を扱います。From<io::Error>とFrom<ParseError>をLoadErrorへ用意し、IoとParseの選択肢で原因を区別します。?を使うから原因が消えるのではなく、変換先の設計で何を保持するかが決まります。

![?で成功と失敗の経路を読む。Resultを受け取る：Ok(value) または Err(error)。Okなら次へ進む：値を使って解析・集計を続ける。Errなら関数から戻る：必要な型へ変換して原因を渡す](figures/result-flow.png)

図：?で成功と失敗の経路を読む。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 5. Ok、Err、Optionを混同しない

第3回のsplit_recordは形式を取り出せないとNoneでした。第5回では取り出せなかった理由と行番号が必要なのでErrを使います。Optionは値の不在を表し、Resultはこの処理が成功したかを表します。用途が違うので、どちらが常に優れているという順序ではありません。

split_onceのOptionをok_or_elseでResultへ変換すると、区切りがなかった場合にその位置のエラーを作れます。エラーを作るクロージャは、今回必要な値を受け取る小さな関数として読み、詳しいキャプチャの議論は第7回で行います。

## 6. 最初の不正行で止める方針

parse_textは各行のResultをcollectします。Result<Vec<Record>,ParseError>という型により、全行が成功すればVec、最初の不正があればそのErrになります。途中までの成功を正常な全件結果として返すことはありません。

不正な行だけを飛ばして継続する方式も用途によって妥当です。その場合は成功結果と不正行の一覧、読み取り途中の失敗をどう返すかを設計し直す必要があります。今回のstrictな方針と、無言でfilter_mapする処理を混ぜないでください。

## 7. ファイル境界と文字コード

std::fs::read_to_stringはファイル全体を読み、UTF-8のStringへ変えます。パスが存在しない場合だけでなく、読み取り権限やUTF-8として不正な内容などもio::Errorになります。解析する前に失敗する入口です。

全体をメモリへ読むので、非常に大きなファイルへの対応を保証していません。教材は小さなローカルファイルを対象にします。ストリーミングや入力サイズ制限が必要なら、BufReadなどを使う設計へ進めますが、それは今回の簡潔な関数とは別の条件です。

## 8. panicとunwrapをどこで使うか

配布の固定例を作った後のexpectや、テスト内のunwrapは、教材の前提が崩れたことを分かりやすくするために使っています。一方、外部ファイルや入力内容を読む本体ではResultを返し、通常想定する失敗をunwrapでパニックへ変えません。

「unwrapが一つでもあれば悪い」「Resultなら何でも安全」という採点はしません。どの前提を守った上で呼び、失敗したとき誰が判断するべきかを説明します。診断演習では、戻り値が失敗を表せない関数で?を使うと拒否される理由も確認します。

![不正行を正常な結果へ混ぜない。1行目：INFO|ok：成功したレコード。2行目：BAD|x：行番号2とunknown level。関数全体の結果：Err。途中結果を全件成功とはしない](figures/strict-policy.png)

図：不正行を正常な結果へ混ぜない。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：?を使わずに、伝播を展開する

<!-- standalone -->
```rust
fn parse_count(text: &str) -> Result<u32, std::num::ParseIntError> {
    let value = match text.parse::<u32>() { Ok(value) => value, Err(error) => return Err(error) };
    Ok(value + 1)
}
fn main() {
    assert_eq!(parse_count("3").unwrap(), 4);
    assert!(parse_count("x").is_err());
}
```

matchは成功した値を次の計算へ渡し、失敗なら現在の関数からErrを返します。?の動きを考えるとき、何の関数が終わるかをこの展開と照合できます。この小例はu32::MAXでの加算を安全に扱う一般的なAPIではなく、与えた入力での失敗伝播の説明です。

#### 確認例2：空ファイルと空行を分ける

<!-- standalone -->
```rust
fn main() {
    assert_eq!("".lines().count(), 0);
    assert_eq!("\n".lines().collect::<Vec<_>>(), [""]);
    assert_eq!("INFO|ok\n".lines().collect::<Vec<_>>(), ["INFO|ok"]);
    assert_eq!("INFO|ok\r\n".lines().collect::<Vec<_>>(), ["INFO|ok"]);
}
```

今回の入力契約で、空ファイルは0件、空行は不正とした理由を、実際のlinesの結果へ対応させます。末尾の改行を持つ通常のファイルを不正にしない一方、途中の空行を無言で除去しません。文字列分割の選択が仕様に影響する例です。

#### 確認例3：Resultのcollectが返すもの

<!-- standalone -->
```rust
fn main() {
    let good: Result<Vec<u32>, _> = ["1", "2"].into_iter().map(str::parse).collect();
    assert_eq!(good.unwrap(), [1, 2]);
    let bad: Result<Vec<u32>, _> = ["1", "x", "3"].into_iter().map(str::parse).collect();
    assert!(bad.is_err());
}
```

型注釈によってVec<Result<...>>ではなくResult<Vec<...>,...>を集めています。最初の失敗で結果全体がErrになるため、1だけを正常な全件結果として返しません。継続して複数の失敗を集めたい場合には、別の戻り値と走査を設計します。

#### 確認例4：表示と分類を別々に使う

<!-- standalone -->
```rust
#[derive(Debug)] enum Error { Empty, Unknown }
fn check(text: &str) -> Result<(), Error> {
    match text { "" => Err(Error::Empty), "INFO" => Ok(()), _ => Err(Error::Unknown) }
}
fn main() {
    assert!(matches!(check(""), Err(Error::Empty)));
    assert!(matches!(check("BAD"), Err(Error::Unknown)));
}
```

呼び出し側が失敗の種類で判断するなら、分類できる型を残すと使いやすくなります。本課題のParseErrorは行番号と固定理由、LoadErrorはIoとParseで分類します。必要な判断材料を型に残したうえで、人向けのDisplayを実装する順で考えます。

## 9. 今回のAPIを一つずつ読む

![9. 今回のAPIを一つずつ読むの表](figures/tables/table-02.png)

[表のテキスト版](figures/tables/table-02.md)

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

use std::{fmt, io, path::Path};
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
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse(ParseError),
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "input: {e}"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Parse(e) => Some(e),
        }
    }
}
impl From<io::Error> for LoadError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ParseError> for LoadError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}
pub fn parse_line(line: &str, number: usize) -> Result<Record, ParseError> {
    let fail = |reason| ParseError {
        line: number,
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
}
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, line)| parse_line(line, i + 1))
        .collect()
}
pub fn load_records(path: &Path) -> Result<Vec<Record>, LoadError> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_text(&text)?)
}
```

### 実装を追う順序

#### parse_line

split_onceで形式を分け、列挙したレベル以外を拒否し、空メッセージを拒否する。入力の行番号をエラーへ残す。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### parse_text

linesの各行へ1始まりの番号を付け、Resultのcollectで最初のErrを返す。空ファイルでは行がないので成功する。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### load_records

read_to_stringのI/O失敗とparse_textの解析失敗を?で伝播し、FromでLoadErrorへ包む。失敗を空のVecに変換しない。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture05_reference::*;
fn main() {
    let records = parse_text("INFO|起動\nWARN|注意").expect("固定例は有効");
    println!("records={}", records.len());
    println!("{}", parse_text("INFO|ok\nBAD|x").unwrap_err());
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml
```

## 11. テストは何を確かめているか

![11. テストは何を確かめているかの表](figures/tables/table-03.png)

[表のテキスト版](figures/tables/table-03.md)

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture05_reference::*;

#[test]
fn valid() {
    assert_eq!(parse_line("INFO|起動", 1).unwrap().message, "起動");
}
#[test]
fn delimiter() {
    assert_eq!(parse_line("INFO", 3).unwrap_err().line, 3);
}
#[test]
fn invalid_level() {
    assert_eq!(
        parse_line("DEBUG|x", 1).unwrap_err().reason,
        "unknown level"
    );
}
#[test]
fn empty_message() {
    assert_eq!(parse_line("INFO|", 1).unwrap_err().reason, "empty message");
}
#[test]
fn correct_line() {
    assert_eq!(parse_text("INFO|ok\nBAD|x").unwrap_err().line, 2);
}
#[test]
fn pipe_in_message() {
    assert_eq!(parse_line("WARN|a|b", 1).unwrap().message, "a|b");
}
#[test]
fn empty_file() {
    assert!(parse_text("").unwrap().is_empty());
}
#[test]
fn blank_line() {
    assert_eq!(parse_text("\n").unwrap_err().line, 1);
}
#[test]
fn missing_file() {
    let dir = TempDir::new();
    assert!(matches!(
        load_records(&dir.0.join("absent")),
        Err(LoadError::Io(_))
    ));
}
#[test]
fn crlf_file() {
    let dir = TempDir::new();
    let path = dir.0.join("log.txt");
    std::fs::write(&path, "INFO|ok\r\nWARN|注意\r\n").unwrap();
    assert_eq!(load_records(&path).unwrap().len(), 2);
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

```rust,compile_fail,E0277
fn parse()->Result<u32,std::num::ParseIntError>{"x".parse()} fn bad()->u32{parse()?} fn main(){let _=bad();}
```

期待する診断はE0277です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第5回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：空ファイル、空行、ファイル不在、CRLFを確認する4件を有効にする。独自に不正UTF-8または権限エラーを再現できる環境では、その確認条件と限界も記す。OS依存の失敗を移植可能な必須テストへ混ぜない。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：入力を全体読み込みする。巨大ファイル、複数エラーをまとめる継続方式、他OSの権限差は未検証。

次へつながる問いは「trait・ジェネリクス・責任分割を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch09-00-error-handling.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。

# 第5回 講義テキスト：エラー処理と入力境界

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第4回では、ログの一行を `Record` という型で表しました。ところが実際のログファイルには、区切りのない行、知らない重要度、空のメッセージが混じります。ファイルそのものが見つからないこともあります。今回の問いは「失敗を、呼び出し側が判断できる情報として渡すにはどうするか」です。

Rustには例外がありません。失敗しうる関数は `Result<T, E>` を返し、成功の値と失敗の値のどちらかを持ちます。失敗は普通の戻り値なので、関数のシグネチャを見れば「この関数は失敗しうるか」「どんな失敗か」が分かります。`?` 演算子を使えば、失敗をそのまま呼び出し元へ渡す処理は一文字で書けます。

Python・Ruby・Javaの例外に慣れていると、最初は書く量が増えたように感じます。その代わりに、どこで失敗が起き、どこで処理されるかがコードの上に残ります。今回はその見返りを具体的に確かめます。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 入力の不正、入出力の失敗、プログラムの不具合を区別し、それぞれ `Result` と `panic!` のどちらで扱うか決められる。
- `?` の動きを、`match` と `From::from` に展開して説明できる。
- 呼び出し側が必要とする情報（行番号、種類、原因）を持つエラー型を設計できる。
- 利用者向けの表示（`Display`）と開発者向けの表示（`Debug`）を分けられる。
- 不正な行で止める方針と、集めて続ける方針を、要件に応じて選べる。

## 1. 失敗には三種類ある

ログを読む処理で起こりうる失敗を並べると、性質の違う三つに分かれます。

![失敗には三種類あるの表（列：種類・例・原因の所在・Rustでの扱い）](figures/tables/table-02.png)

前の二つは、プログラムが正しくても起こります。利用者が間違ったファイルを渡すことは想定の範囲内で、プログラムはそれを報告して適切に終わるべきです。だから `Result` で返し、呼び出し側に判断を任せます。

三つ目は、起きたらコードを直すべき事態です。処理を続けると、壊れた状態のまま誤った結果を出すかもしれません。`panic!` はその場で処理を止め、どこで前提が崩れたかを表示します。

![入力の失敗を、発生した境界で区別する。パスから読む：read_to_string → io::Error。各行を解析する：parse_text → 行番号付きParseError。呼び出し元へ返す：LoadError::Io / LoadError::Parse](figures/input-boundary.png)

図1：失敗は、それが発生した境界（ファイルの読み込み、行の解析）ごとに型を分けて返す。

## 2. `Result` は値、例外は制御の流れ

`Result<T, E>` は、標準ライブラリで次のように定義された普通の `enum` です。

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

失敗しうる関数は、これを戻り値として返します。呼び出し側は `match` で両方の場合を書きます。

<!-- standalone -->
```rust
fn parse_level(text: &str) -> Result<u8, String> {
    match text {
        "INFO" => Ok(0),
        "WARN" => Ok(1),
        "ERROR" => Ok(2),
        other => Err(format!("unknown level: {other}")),
    }
}

fn main() {
    for input in ["WARN", "DEBUG"] {
        // Result は値なので、match で場合分けする。Err の場合を書き忘れるとコンパイルエラー
        match parse_level(input) {
            Ok(level) => println!("{input} -> {level}"),
            Err(reason) => println!("{input} -> 失敗: {reason}"),
        }
    }
}
```

Pythonで同じことを書くと、失敗は例外として関数の外へ飛び出します。シグネチャには現れません。

<!-- compare -->
```python
def parse_level(text: str) -> int:
    levels = {"INFO": 0, "WARN": 1, "ERROR": 2}
    if text not in levels:
        raise ValueError(f"unknown level: {text}")
    return levels[text]

def summarize(lines: list[str]) -> int:
    # parse_level が例外を投げることは、この関数の見た目からは分からない
    return sum(parse_level(line) for line in lines)

try:
    print(summarize(["INFO", "WARN", "DEBUG"]))
except ValueError as e:
    print("失敗:", e)
```

`summarize` を読んだだけでは、この関数が `ValueError` を投げうることは分かりません。例外を捕まえる `try` がどこにあるかは、呼び出しの連鎖をさかのぼって探すことになります。

Javaの検査例外（checked exception）は、この問題に対する一つの答えでした。`throws IOException` をシグネチャに書かせ、捕まえるか宣言するかをコンパイラが強制します。

<!-- compare -->
```java
import java.io.*;
import java.nio.file.*;

class Main {
    // 検査例外はシグネチャに現れる
    static String read(Path path) throws IOException {
        return Files.readString(path);
    }

    // 非検査例外（RuntimeException）は現れない
    static int parseLevel(String text) {
        return switch (text) {
            case "INFO" -> 0;
            case "ERROR" -> 2;
            default -> throw new IllegalArgumentException("unknown level: " + text);
        };
    }

    public static void main(String[] args) {
        try {
            read(Path.of("absent.log"));
        } catch (IOException e) {
            System.out.println("I/O: " + e.getClass().getSimpleName());
        }
        try {
            parseLevel("DEBUG");
        } catch (IllegalArgumentException e) {
            System.out.println("引数: " + e.getMessage());
        }
    }
}
```

Javaでは、検査例外と非検査例外で扱いが分かれ、ラムダ式の中では検査例外が書きにくい、といった事情から、非検査例外に寄せる設計も広く使われています。Rustの `Result` は、検査例外の「シグネチャに現れる」性質を持ちながら、ただの値なので、変数に入れる、`Vec` に集める、クロージャから返す、といった操作が普通にできます。

## 3. `unwrap`・`expect`・`panic!` を使う場所

`Result` や `Option` から値を取り出す最短の方法は `unwrap` です。`Err` や `None` だったときはパニックします。`expect` は同じ動きで、パニック時のメッセージを指定できます。

<!-- standalone -->
```rust
fn main() {
    // 固定の文字列なので、解析が成功することはコードを見れば分かる
    let port: u16 = "8080".parse().expect("定数は正しい数値");
    println!("port = {port}");

    // 外部から来る値にはこの書き方をしない。Result のまま扱う
    let from_user = "80a80";
    match from_user.parse::<u16>() {
        Ok(p) => println!("port = {p}"),
        Err(e) => println!("ポート番号として読めない: {e}"),
    }
}
```

使い分けの基準は、第1節の分類そのものです。失敗したらプログラムの誤り、と言える場所では `expect` を使い、なぜ失敗しないと言えるのかをメッセージに書きます。外部の入力や環境に由来する失敗には使いません。

よくある誤解は、`unwrap` を「とりあえず動かすための仮の書き方」だと思い込むことです。仮のつもりの `unwrap` は、そのまま残って本番でパニックします。テストコードの中では `unwrap` を使ってかまいません。失敗したらテストの失敗として報告されるからです。

`panic!` は、前提が崩れたことを検出したときに自分で呼びます。`assert!` は「条件が偽ならパニック」の省略形で、関数の前提を書くのに使います。

<!-- standalone -->
```rust
/// 平均を求める。空のスライスは呼び出し側で除外しておく約束。
fn average(values: &[u32]) -> u32 {
    // 約束が破られたら、それは呼び出し側のコードの誤り。Result ではなく panic で知らせる
    assert!(!values.is_empty(), "average: 空のスライスは渡さない約束");
    values.iter().sum::<u32>() / values.len() as u32
}

fn main() {
    let samples = vec![3, 5, 7];
    if !samples.is_empty() {
        println!("average = {}", average(&samples));
    }
}
```

この約束を `Result` で表す設計もありえます。空の入力が利用者のデータから普通に来うるなら `Result` に、呼び出し側のコードだけが渡しうるなら `assert!` に、と第1節の分類で決めます。

## 4. `Option` と `Result` を行き来する

`Option<T>` は「値がないかもしれない」、`Result<T, E>` は「失敗したかもしれない、その理由は `E`」です。値がないことが失敗にあたる場面では、`Option` を `Result` に変換して理由を付けます。

<!-- standalone -->
```rust
fn split(line: &str) -> Result<(&str, &str), String> {
    // split_once は Option を返す。ok_or_else で None に理由を付けて Result にする
    line.split_once('|')
        .ok_or_else(|| format!("区切りがない: {line:?}"))
}

fn main() {
    println!("{:?}", split("INFO|起動"));
    println!("{:?}", split("INFO 起動"));

    // 逆に Result → Option は ok()。理由を捨てて「あれば使う」
    let numbers: Vec<u32> = ["1", "x", "3"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("{numbers:?}");
}
```

`ok_or` と `ok_or_else` の違いは、失敗の値を作るタイミングです。`ok_or(format!(..))` は成功したときにも文字列を作ってしまいます。作るのに手間がかかる値なら、失敗したときだけ動くクロージャを渡す `ok_or_else` にします。

`Result` の中身を変換するメソッドもそろっています。

![Option と Result を行き来するの表（列：メソッド・変えるもの・使いどころ）](figures/tables/table-03.png)

<!-- standalone -->
```rust
fn port_of(entry: &str) -> Result<u16, String> {
    entry
        .split_once(':')
        .ok_or("':' がない".to_string()) // Option → Result
        .and_then(|(_, port)| port.parse::<u16>().map_err(|e| e.to_string())) // 次の失敗しうる処理
        .map(|p| p.max(1)) // 成功した値を加工
}

fn main() {
    println!("{:?}", port_of("localhost:8080"));
    println!("{:?}", port_of("localhost"));
    println!("{:?}", port_of("localhost:http"));
    println!("{}", port_of("x").unwrap_or(80));
}
```

## 5. `?` 演算子

`?` は、「`Ok` なら中身を取り出して続け、`Err` なら関数から返す」という `match` の省略形です。

![?で成功と失敗の経路を読む。Resultを受け取る：Ok(value) または Err(error)。Okなら次へ進む：値を使って解析・集計を続ける。Errなら関数から戻る：必要な型へ変換して原因を渡す](figures/result-flow.png)

図2：`?` の二つの経路。`Ok` なら値を取り出して次の行へ、`Err` なら変換して関数から戻る。

<!-- standalone -->
```rust
use std::num::ParseIntError;

// ? を使った書き方
fn sum_pair(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = a.parse()?;
    let y: u32 = b.parse()?;
    Ok(x + y)
}

// ? を展開した書き方（意味はほぼ同じ）
fn sum_pair_expanded(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = match a.parse() {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)), // ここで失敗の型が変換される
    };
    let y: u32 = match b.parse() {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)),
    };
    Ok(x + y)
}

fn main() {
    println!("{:?}", sum_pair("2", "3"));
    println!("{:?}", sum_pair_expanded("2", "x"));
}
```

展開した形にある `From::from(e)` が重要です。`?` は失敗を返す前に、関数の戻り値の失敗型へ変換します。この変換の仕組みは第7節で使います。

`?` は戻り値が `Result`（または `Option`）の関数の中でしか使えません。戻り値が `u32` の関数で使うと E0277 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。失敗を返す先がないからです。

`Option` を返す関数の中では、`Option` に `?` を使えます。`None` なら関数から `None` を返します。ただし、`Result` を返す関数の中で `Option` に `?` を使うことはできません。`ok_or` で理由を付けて `Result` にしてから `?` を使います。

## 6. 呼び出し側が判断できるエラー型

失敗の型を `String` にすると、書くのは簡単ですが、呼び出し側は文字列を読むことしかできません。「何行目で失敗したか」を取り出すには文字列を解析し直すことになります。`logsum` も、行番号と理由を持つ構造体 `ParseError` を使います。ここでは `Display` と `Error` を手で実装して仕組みを確かめ、第10節で `thiserror` の derive に置き換えます。

<!-- standalone -->
```rust
use std::fmt;

#[derive(Debug, PartialEq, Eq)] // Debug：開発者向けの表示。テストの assert_eq! にも必要
struct ParseError {
    line: usize,
    reason: &'static str,
}

// Display：利用者向けの表示。{} と to_string() で使われる
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

// Error trait を実装すると、ほかのエラーの原因になれ、Box<dyn Error> にも入る
impl std::error::Error for ParseError {}

fn check(line: &str, number: usize) -> Result<(), ParseError> {
    if line.contains('|') {
        Ok(())
    } else {
        Err(ParseError {
            line: number,
            reason: "missing delimiter",
        })
    }
}

fn main() {
    let error = check("INFO", 3).unwrap_err();
    println!("{error}"); // line 3: missing delimiter
    println!("{error:?}"); // ParseError { line: 3, reason: "missing delimiter" }
    assert_eq!(error.line, 3); // 呼び出し側は行番号をフィールドとして取り出せる
}
```

`Display` と `Debug` の役割は分けて考えます。`Display` はエラーメッセージとして利用者に見せる文で、`Debug` はデバッグやテストの失敗表示で使う、構造がそのまま見える表示です。

失敗の種類が複数あるときは `enum` にします。`logsum` の `LoadError` も、ファイルの読み込みの失敗と、解析の失敗を区別します。

<!-- standalone -->
```rust
use std::{error::Error, fmt, io};

#[derive(Debug)]
struct ParseError {
    line: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: invalid", self.line)
    }
}

impl Error for ParseError {}

#[derive(Debug)]
enum LoadError {
    Io(io::Error),
    Parse(ParseError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(_) => write!(f, "ファイルを読めない"),
            LoadError::Parse(_) => write!(f, "形式が正しくない"),
        }
    }
}

impl Error for LoadError {
    // 包んでいる元のエラーを返す。原因の連鎖をたどれるようになる
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::Io(e) => Some(e),
            LoadError::Parse(e) => Some(e),
        }
    }
}

fn main() {
    let errors = [
        LoadError::Io(io::Error::new(io::ErrorKind::NotFound, "absent.log")),
        LoadError::Parse(ParseError { line: 2 }),
    ];
    for error in &errors {
        // 種類で処理を分けられる
        let hint = match error {
            LoadError::Io(_) => "パスを確かめる",
            LoadError::Parse(_) => "ファイルの中身を確かめる",
        };
        println!("{error} / 原因: {} / {hint}", error.source().unwrap());
    }
}
```

`enum` にした効果は、種類を追加したときに現れます。`LoadError` に `Encoding` という種類を足すと、それを扱っていない `match` がすべてコンパイルエラー（E0004）になります（[non_exhaustive.rs](../examples/diagnostics/non_exhaustive.rs)）。例外の `catch` 漏れは実行してみるまで分かりませんが、`enum` の扱い漏れはコンパイル時に見つかります。

失敗の型はシグネチャで一つに決まるので、途中で別の型の `Err` を返すと E0308 になります（[mismatched_err.rs](../examples/diagnostics/mismatched_err.rs)）。

## 7. `From` と `?` で失敗の型をつなぐ

ファイルを読んで解析する関数の中では、`read_to_string` が `io::Error` を、`parse_text` が `ParseError` を返します。関数の失敗型は `LoadError` です。`?` が展開時に `From::from` を呼ぶので、`From<io::Error> for LoadError` と `From<ParseError> for LoadError` を実装しておけば、どちらにも `?` が使えます。

![関数の中で発生するio::ErrorやParseErrorは、?を通るときにFrom::fromで関数の失敗型LoadErrorへ変換されて返る。From実装がない組み合わせはE0277になる。](figures/from-conversion.png)

図3：`?` は `Err(e)` を `Err(From::from(e))` にして返す。変換先は関数の戻り値の型で決まる。

<!-- standalone -->
```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    Number(ParseIntError),
}

// この実装があると、ParseIntError に ? を使ったとき ConfigError::Number に変換される
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Number(e)
    }
}

fn read_workers(entry: Option<&str>) -> Result<usize, ConfigError> {
    let text = entry.ok_or(ConfigError::Missing("workers"))?;
    let n = text.trim().parse::<usize>()?; // ParseIntError → ConfigError
    Ok(n)
}

fn main() {
    for entry in [Some(" 4 "), None, Some("four")] {
        match read_workers(entry) {
            Ok(n) => println!("workers = {n}"),
            Err(ConfigError::Missing(key)) => println!("{key} が設定されていない"),
            Err(ConfigError::Number(e)) => println!("数値でない: {e}"),
        }
    }
}
```

`From` を実装していない型に `?` を使うと、「`?` couldn't convert the error to `LoadError`」という E0277 になります（[missing_from.rs](../examples/diagnostics/missing_from.rs)）。

`From` による変換は自動ですが、そのぶん文脈が足りないことがあります。`io::Error` の「No such file or directory」には、どのファイルだったかが含まれません。文脈を足したいときは、`map_err` で明示的に包みます。

<!-- standalone -->
```rust
use std::{fmt, io, path::Path};

#[derive(Debug)]
struct ReadError {
    path: String,
    source: io::Error,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} を読めない: {}", self.path, self.source)
    }
}

fn read(path: &Path) -> Result<String, ReadError> {
    std::fs::read_to_string(path).map_err(|source| ReadError {
        path: path.display().to_string(), // 失敗したときだけパスを文字列にする
        source,
    })
}

fn main() {
    match read(Path::new("absent.log")) {
        Ok(text) => println!("{} bytes", text.len()),
        Err(e) => println!("{e}"),
    }
}
```

## 8. `main` から失敗を返す

`main` も `Result` を返せます。`fn main() -> Result<(), E>` と書くと、`Err` が返ったときに `E` の `Debug` 表示が標準エラーに出て、終了コード1で終わります。

<!-- standalone -->
```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let n: u32 = "42".parse()?; // main の中でも ? が使える
    println!("n = {n}");
    Ok(())
}
```

手軽ですが、表示が `Debug` なので利用者向けには読みにくく、終了コードも1しか選べません。種類ごとに終了コードを変え、`Display` で表示したいときは、`std::process::ExitCode` を返します。

<!-- standalone -->
```rust
use std::process::ExitCode;

#[derive(Debug)]
enum AppError {
    Usage,
    Input(String),
}

fn run(args: &[&str]) -> Result<usize, AppError> {
    let first = args.first().ok_or(AppError::Usage)?;
    if first.is_empty() {
        return Err(AppError::Input("空のパス".into()));
    }
    Ok(first.len())
}

fn main() -> ExitCode {
    match run(&["sample.log"]) {
        Ok(n) => {
            println!("ok: {n}");
            ExitCode::SUCCESS
        }
        Err(AppError::Usage) => {
            eprintln!("使い方: logsum <path>");
            ExitCode::from(2) // 使い方の誤りは 2
        }
        Err(AppError::Input(reason)) => {
            eprintln!("入力の誤り: {reason}");
            ExitCode::from(3)
        }
    }
}
```

`main` を短く保ち、本体を `run` のような関数に移して `Result` を返させる形は、CLIでよく使われます。`main` の役目は、失敗を表示と終了コードへ変換することだけになります。動作例の [exit_code](../examples/demo/src/bin/exit_code.rs) は、これに `source()` の連鎖をたどる表示を加えたものです。第8回のCLIはこの形で作ります。

![ライブラリはthiserrorで定義した型付きのエラーを返し、呼び出し側が種類で分岐できるようにする。CLIのmainはanyhowで文脈を足し、利用者向けのメッセージを標準エラーに出して終了コード1で終わる。](figures/error-layers.png)

図4：ライブラリは「何が起きたか」を型で返し、CLI は「何をしようとしていたか」を足して人に伝える。

## 9. 不正な行で止めるか、集めて続けるか

ファイルの途中に不正な行があったとき、取りうる方針は二つあります。

- 止める（strict）：最初の不正な行で処理をやめ、その行を報告する。結果を使うのは全行が正しいときだけ。
- 集めて続ける（lenient）：正しい行は使い、不正な行は一覧にして報告する。

![不正行を正常な結果へ混ぜない。1行目：INFO|ok：成功したレコード。2行目：BAD|x：行番号2とunknown level。関数全体の結果：Err。途中結果を全件成功とはしない](figures/strict-policy.png)

図5：止める方針（`Policy::Stop`）。2行目が不正なら、1行目が正しくても全体は `Err` になる。

どちらが正しいかは要件で決まります。`logsum` では、呼び出し側が `Policy::Stop` と `Policy::Skip` のどちらかを選び、CLIでは `--skip` を付けたときに続ける方針になります。会計の集計なら、一行でも読めない行があるのに合計を出すのは危険です。アクセスログの概況なら、壊れた行を飛ばして傾向を見るほうが役に立ちます。決めずに書き始めると、「不正な行は黙って飛ばす」という第三の、たいてい望ましくない方針になりがちです。

止める方針は、`Result` のイテレータを `collect` するだけで書けます。`Iterator<Item = Result<T, E>>` を `Result<Vec<T>, E>` に集めると、最初の `Err` で反復を止めて、その `Err` を返します。

<!-- standalone -->
```rust
fn parse(line: &str) -> Result<u32, String> {
    line.parse().map_err(|_| format!("数値でない: {line:?}"))
}

fn main() {
    let good = ["1", "2", "3"];
    let bad = ["1", "x", "3", "y"];

    // 止める：最初の Err で終わる
    let strict: Result<Vec<u32>, String> = good.iter().map(|l| parse(l)).collect();
    println!("{strict:?}");
    let strict: Result<Vec<u32>, String> = bad.iter().map(|l| parse(l)).collect();
    println!("{strict:?}"); // "x" だけが報告され、"y" までは見ない

    // 集めて続ける：成功と失敗に分ける
    let (ok, err): (Vec<_>, Vec<_>) = bad.iter().map(|l| parse(l)).partition(|r| r.is_ok());
    let values: Vec<u32> = ok.into_iter().map(Result::unwrap).collect();
    let errors: Vec<String> = err.into_iter().map(Result::unwrap_err).collect();
    println!("values={values:?} errors={errors:?}");
}
```

`partition` の後の `unwrap` は、`is_ok` で分けた直後なので失敗しません。これは第3節の「失敗しないと言える場所」の例です。動作例の [policies](../examples/demo/src/bin/policies.rs) は、`logsum` の `parse_text` を二つの方針で呼び比べています。

## 10. `Box<dyn Error>` と外部クレート

アプリケーションの最上位では、失敗の種類ごとに `enum` を定義するのが重い場合があります。`Box<dyn std::error::Error>` は「`Error` を実装した何らかの型」を入れられる箱で、`?` は多くのエラー型をこの箱へ自動で変換します。

<!-- standalone -->
```rust
use std::error::Error;

// 種類の違う失敗を、型を決めずに返す
fn first_number(text: &str) -> Result<u32, Box<dyn Error>> {
    let line = text.lines().next().ok_or("空の入力")?; // &str → Box<dyn Error>
    let n = line.trim().parse::<u32>()?; // ParseIntError → Box<dyn Error>
    Ok(n)
}

fn main() {
    for text in ["42\n7", "", "abc"] {
        match first_number(text) {
            Ok(n) => println!("{n}"),
            Err(e) => {
                // 型の情報は消えている。必要なら downcast_ref で調べる
                let is_parse = e.downcast_ref::<std::num::ParseIntError>().is_some();
                println!("失敗: {e} (ParseIntError: {is_parse})");
            }
        }
    }
}
```

便利な反面、呼び出し側は `match` で種類を分けられなくなります。ライブラリとして公開する関数は具体的な `enum` を返し、アプリケーションの `main` に近い層で `Box<dyn Error>` にまとめる、という分担が一般的です。動作例の [boxed_error](../examples/demo/src/bin/boxed_error.rs) で、配布コードの `ParseError` と組み合わせた例を動かせます。

実務では、この二つの役割を外部クレートで書くことが多く、`logsum` もそうしています。今回から `Cargo.toml` に依存を二つ足します。

```toml
[dependencies]
anyhow = "=1.0.105"
thiserror = "=2.0.21"
```

`=` を付けた版の指定は「この版だけを使う」という意味です。講座では全員が同じ版で同じ結果を得られるように固定しています。実務のライブラリでは `"2.0"` のように範囲で書き、実際に使う版は `Cargo.lock` で固定するのが普通です。`cargo build --locked` は、`Cargo.lock` と食い違う解決が必要になったときに失敗します。

![Box<dyn Error> と外部クレートの表（列：クレート・使う側・役割・logsum での場所）](figures/tables/table-04.png)

`thiserror` で書いた `logsum` のエラー型です。

```rust
use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// 一行が読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParseErrorKind {
    #[error("区切り文字 | がありません")]
    MissingSeparator,
    #[error("レベルまたはメッセージが空です")]
    EmptyField,
    #[error("不明なレベル {0:?} です")]
    UnknownLevel(String),
}

/// 何行目が、なぜ読めなかったか。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{line}行目: {kind}")]
pub struct ParseError {
    pub line: usize,
    pub kind: ParseErrorKind,
}

/// ファイルから読み込むときの失敗。
#[derive(Debug, Error)]
pub enum LoadError {
    #[error("{} を読めません", path.display())]
    Io {
        path: PathBuf,
        #[source] // Error::source() で元の io::Error をたどれる
        source: io::Error,
    },
    #[error(transparent)] // 表示も source() も中身の ParseError に任せる
    Parse(#[from] ParseError), // From<ParseError> for LoadError を生成する
}
```

属性と、生成されるコードの対応は次のとおりです。

![Box<dyn Error> と外部クレートの表（列：属性・生成されるもの・第6・7節で手で書いたもの）](figures/tables/table-05.png)

derive が生成するのは、手で書いた場合と同じ普通のRustのコードです。手で一度書いておくと、derive が何をしているのかが読めます。よくある誤解は、`thiserror` を使うと例外のような特別な仕組みが入ると思い込むことです。`LoadError` は相変わらず `Result` の `Err` に入る普通の値で、`match` で種類を分けられます。

`Io` の種類には、手書きの版にはなかった `path` を持たせました。`io::Error` の表示は「No such file or directory (os error 2)」のように、どのファイルかを含みません。複数のファイルを読むCLIでは、どのファイルで失敗したかが分からないと利用者は対処できません。`io::Error` を `?` でそのまま変換せず、`map_err` で `path` を足してから返します。

```rust
pub fn load(path: &Path, policy: Policy) -> Result<Parsed, LoadError> {
    // io::Error には、どのファイルかの情報がない。ここで path を足す。
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    // ParseError → LoadError は #[from] が生成した From で変換される。
    Ok(parse_text(&text, policy)?)
}
```

CLI側の `main` は `anyhow::Result<()>` を返します。ライブラリの `LoadError` は `?` で `anyhow::Error` に変換され、`with_context` で「何をしようとしていたか」が一段足されます。

```rust
use anyhow::{Context, bail};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let Some(path) = args.next().map(PathBuf::from) else {
        bail!("使い方: logsum PATH [--skip]"); // bail! は Err(anyhow!(...)) を返す
    };
    // (中略：--skip の解析)
    // with_context のクロージャは、失敗したときだけ呼ばれて文字列を作る。
    let parsed = load(&path, policy)
        .with_context(|| format!("{} の集計に失敗しました", path.display()))?;
    println!("受け付けた行: {}", parsed.records.len());
    Ok(())
}
```

ファイルがないときの表示です。`anyhow` は `main` から返った `Err` を、文脈と `source()` の連鎖をたどって表示し、終了コード1で終わります。

```text
Error: absent.log の集計に失敗しました

Caused by:
    0: absent.log を読めません
    1: No such file or directory (os error 2)
```

一行目が `with_context` で足した文脈、`0:` が `LoadError::Io` の表示、`1:` が `#[source]` でつないだ `io::Error` です。利用者は「どのファイルを」「なぜ」読めなかったかを一度に読めます。

ライブラリの関数が `anyhow::Error` を返さない理由もここにあります。`anyhow::Error` に入れると、呼び出し側は `match` で `Io` と `Parse` を分けられなくなります。第9回で複数のファイルを並行に読むとき、`LoadError::Io { path, .. }` から失敗したファイル名を取り出すのは、型が残っているからできることです。

## 11. Rubyの例外と、Rustの `Result`

Rubyでは `begin`/`rescue` で例外を捕まえ、`retry` や `ensure` で後始末をします。どのメソッドが何を投げるかは、ドキュメントを読むか実行して確かめることになります。

<!-- compare -->
```ruby
def parse_line(line, number)
  level, message = line.split("|", 2)
  raise ArgumentError, "line #{number}: missing delimiter" if message.nil?
  raise ArgumentError, "line #{number}: unknown level" unless %w[INFO WARN ERROR].include?(level)
  [level, message]
end

def load(text)
  text.lines(chomp: true).each_with_index.map { |line, i| parse_line(line, i + 1) }
end

begin
  p load("INFO|ok\nBAD|x")
rescue ArgumentError => e
  puts "失敗: #{e.message}"
end
begin
  File.read("absent.log")
rescue Errno::ENOENT => e
  puts "I/O: #{e.class}"
end
```

`load` は `parse_line` の例外をそのまま通しています。Rustの `parse_text` が `Policy::Stop` で最初の `Err` を返すのと、結果としては同じ動きです。違いは、Rustでは `parse_text` のシグネチャに `Result<Parsed, ParseError>` と書かれ、呼び出し側が `Err` を扱わないとコンパイルが通らないことです。`Result` を受け取って何もしないと、`unused_must_use` の警告が出ます。

## 12. 配布コードを読む：logsum に `error` と `parse` を足す

第4回の `logsum` は、読めない行を `None` で表し、数えて読み飛ばしていました。今回は `error` module と `parse` module を足し、読めない理由を型で返します。止めるか続けるかは、呼び出し側が `Policy` で選びます。完成例は [solutions/reference/src/parse.rs](../solutions/reference/src/parse.rs) と [error.rs](../solutions/reference/src/error.rs) にあります。

![配布コードを読む：logsum に error と parse を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-06.png)

`parse_text` の中心は、一行の結果と方針の組に対する `match` です。

```rust
match (parse_line(line, index + 1), policy) {
    (Ok(record), _) => parsed.records.push(record),
    (Err(error), Policy::Stop) => return Err(error),
    (Err(error), Policy::Skip) => parsed.rejected.push(error),
}
```

組（タプル）で `match` すると、二つの条件の組み合わせが一覧になり、扱い漏れがあればE0004になります。`if policy == Policy::Stop { ... }` と書くより、どの組み合わせで何をするかが読み取りやすくなります。

`parse_line` でよくある誤りは、`line.split('|')` で全部分けてしまうことです。メッセージに `|` が含まれる行（`WARN|a|b`）で、メッセージが `a` だけになります。第3回の `split_line` と同じく `split_once` を使います。

`parse_text` でよくある誤りは、行番号を0から数えることと、空行や注釈行を行番号から外してしまうことです。`enumerate` は0から始まるので `i + 1` にし、読み飛ばす行も数えます。エディタの行番号と一致しないと、利用者はどの行を直せばよいか分かりません。テスト `stop_policy_returns_first_error` がこれを見つけます。

行を分ける方法にも落とし穴があります。Windowsで作ったファイルは行末が `\r\n` です。`str::lines` は `\n` と `\r\n` の両方を行末として扱うので、`\r` がメッセージに残りません。`split('\n')` で分けると、各行の末尾に `\r` が残り、最後に空の要素も一つ増えます。

<!-- standalone -->
```rust
fn main() {
    let text = "INFO|a\r\nWARN|b\r\n";
    let by_lines: Vec<&str> = text.lines().collect();
    let by_split: Vec<&str> = text.split('\n').collect();
    println!("{by_lines:?}"); // ["INFO|a", "WARN|b"]
    println!("{by_split:?}"); // ["INFO|a\r", "WARN|b\r", ""]
}
```

`load` でよくある誤りは、`fs::read_to_string(path)?` と書いて `io::Error` をそのまま返すことです。`LoadError` に `From<io::Error>` がないので、これはE0277で拒否されます。`From<io::Error>` を足してコンパイルを通す直し方もありますが、ファイル名が失われます。

```sh
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml -- shared/data/invalid.log --skip
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml -- shared/data/invalid.log
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml --bin exit_code -- absent.log
echo $?
```

動作例には、本文の節に対応する実行プログラムが四つあります。

![配布コードを読む：logsum に error と parse を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-07.png)

表で参照しているもの：[option_result](../examples/demo/src/bin/option_result.rs)、[exit_code](../examples/demo/src/bin/exit_code.rs)、[policies](../examples/demo/src/bin/policies.rs)、[boxed_error](../examples/demo/src/bin/boxed_error.rs)

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。第3・4回のテストは `tests/lesson03.rs` と `tests/lesson04.rs` に残っています。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-08.png)

`default_policy_is_stop` は、既定値という「要件として決めたこと」をテストで固定しています。続ける方針は便利ですが、利用者が気づかないうちに壊れた行を読み飛ばします。既定を止める方にしておけば、続けたい利用者は `--skip` を付けるという明示的な選択をすることになります。

## 14. 演習・事後課題・設計課題

授業内の演習は この回の最後の[演習問題](#演習問題)にあります。`starter` の初期状態では、`cargo check` は成功し、`requirements` のテストは0件成功・6件失敗・4件保留になります。`error.rs` のエラー型は配布済みで、`parse.rs` の三つの関数が `todo!` になっています。

```sh
cd lectures/05-error-handling/exercises/starter
cargo test --locked parse_line_reports_reason_and_line
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-09.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[missing_from.rs](../examples/diagnostics/missing_from.rs)、[non_exhaustive.rs](../examples/diagnostics/non_exhaustive.rs)、[mismatched_err.rs](../examples/diagnostics/mismatched_err.rs)

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、注釈行・既定の方針・`From` による変換・続ける方針のテストを通すことと、`ParseErrorKind` に種類を一つ足して、CLIの表示がどう変わるかを記録することです。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題は、要求文だけを渡す演習です。複数のファイルを受け取り、一つが読めなくても残りを読み続け、失敗をパスと行番号つきで報告し、終了コードを0・1・2で分ける、という要求を、エラーの型と `main` の設計として行います。受け入れ条件は、バイナリを外から起動して出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分のテストは自分で決めます。手順と評価の観点は [設計課題の説明](#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- 外部の入力と環境に由来する失敗は `Result` で返し、自分のコードの誤りは `panic!` で止める。
- `?` は `match` と `From::from` の省略形。失敗の型をつなぐには `From` を実装し、文脈を足すには `map_err` を使う。ライブラリは `thiserror` で型を残し、アプリケーションは `anyhow` で文脈を足す。
- エラー型は、呼び出し側が判断に使う情報（種類、行番号、原因）を持たせて設計する。止めるか続けるかの方針は、要件として先に決める。

今回扱わなかったものもあります。`anyhow` の `downcast_ref` による型の取り出し、パニックを捕まえる `catch_unwind`、`#[non_exhaustive]` 属性による公開エラー型の拡張、`Error::provide` によるバックトレースの受け渡しは、発展編の内容です。

次回は trait とジェネリクスです。今回、`Display`・`Error`・`From` という三つの trait を自分の型に実装し、`thiserror` にその実装を生成させました。`?` が `From` を呼ぶのも、`Box<dyn Error>` が `Error` を実装した型を受け取るのも trait の仕組みです。次回は、自分で trait を定義する側に回ります。

## 一次資料

- [The Rust Programming Language 9. Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)：`panic!` と `Result`、`?`、使い分けの指針。
- [std::result](https://doc.rust-lang.org/std/result/index.html)：`Result` のメソッドと、`?` の説明。
- [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html)：`source` と、エラー型の設計の指針。
- [std::process::ExitCode](https://doc.rust-lang.org/std/process/struct.ExitCode.html)：`main` から終了コードを返す。
- [The Rust Reference: The question mark operator](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-question-mark-operator)：`?` の正式な意味。
- [thiserror](https://docs.rs/thiserror/2.0.21/thiserror/) と [anyhow](https://docs.rs/anyhow/1.0.105/anyhow/)：第10節で使った外部クレート。講座で固定した版の文書。

## 演習問題

`logsum` に `error` と `parse` module を足す。読めない行の理由を型で返し、不正な行で止めるか記録して続けるかを `Policy` で選べるようにする。ライブラリのエラー型は `thiserror` で定義し、CLIの `main` は `anyhow` で文脈を足す。

### 実装の契約

`src/line.rs` と `src/model.rs` は第4回の完成例と同じ。自分の第4回の解答を使う場合は、今回の `Cargo.toml`（`anyhow` と `thiserror` の依存）と `Cargo.lock` もコピーする。`src/error.rs` のエラー型と `src/main.rs` は配布済みで、対象は `src/parse.rs` の三つの関数。

#### parse_line

split_onceで最初の | だけを分け、左右を trim する。区切りがなければ `MissingSeparator`、どちらかが空なら `EmptyField`、レベルが不明なら `UnknownLevel(表記)` を、渡された行番号と一緒に `ParseError` で返す。

#### parse_text

lines と enumerate で行番号（1始まり、空行と `#` 行も数える）を付け、空行と `#` 行は読み飛ばす。`(parse_line の結果, policy)` の組で `match` し、`Stop` なら最初の `Err` を返し、`Skip` なら `Parsed::rejected` に集めて続ける。

#### load

fs::read_to_string の失敗は `map_err` で `LoadError::Io { path, source }` にしてファイル名を残す。解析の失敗は `?` が `#[from]` の `From` で `LoadError::Parse` に変換する。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` を、複数のファイルを一度に読めるようにする。一つのファイルが読めなくても、残りのファイルは読み続け、何が失敗したかを利用者に正確に伝える。この変更を、エラーの型と終了コードの設計として行う。

#### 要求

- `logsum PATH... [--skip]` の形で、一つ以上のパスを受け取る。`--skip` は全ファイルに効く。
- ファイルごとに、読めたら標準出力に `PATH: 受理N件・拒否M件` を一行書く。`PATH` は引数で渡されたとおりに書く。
- 読めなかったファイル（存在しない、読む権限がない、`--skip` なしで不正な行がある）は、標準エラーに `logsum: PATH: 理由` を一行書き、次のファイルへ進む。不正な行が理由なら、理由に行番号（`2行目` など）を含める。
- 最後に標準出力へ `合計: 受理N件・拒否M件` を書く。合計は読めたファイルだけで数える。
- 終了コードは、すべて読めたら0、一つでも読めなかったら1、使い方の誤り（パスがない、知らないオプション）なら2。使い方の誤りでは、ファイルを読まず、標準出力にも何も書かない。

失敗をどこで集めるか（`Vec<LoadError>` に溜める、ファイルごとにその場で報告する）、ライブラリの関数を足すか `main` だけで組み立てるか、`main` が `anyhow::Result` を返す今の形を保つか `ExitCode` を返す形に変えるかは自分で決める。

#### 受け入れ条件

[design/acceptance.rs](../exercises/design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストは一時ディレクトリに入力を作り、バイナリを起動して、標準出力・標準エラー・終了コードだけを確かめる。

```sh
cd lectures/05-error-handling/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

![受け入れ条件の表（列：テスト・確かめる振る舞い）](figures/tables/table-10.png)

加えて、自分で決めた関数や型に対するテストを二つ以上書く。そのうち一つは、エラーの `source()` をたどったときに元の `io::Error` か `ParseError` に届くことを確かめるものにする。

#### 提出物

- 実装と、受け入れテスト5件・自作テストの実行結果。
- 設計メモ（A4一枚程度）：失敗の集め方を二案以上比べ、選んだ理由。比べる観点は、失敗の情報（パス、行番号、元のエラー）がどこまで残るか、終了コードの決め方が一か所にまとまるか、ライブラリとして他から呼ぶときに使いやすいか。

#### 評価の観点

![評価の観点の表（列：観点・配点・基準）](figures/tables/table-11.png)

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

# 第5回 講義テキスト：エラー処理と入力境界

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第4回では、ログの一行を`Record`という型で表しました。ところが、実際のログファイルには、区切りのない行や、知らない重要度の行、メッセージが空の行などが混じっています。それどころか、読もうとしたファイルそのものが見つからないこともあります。第4回では、こうした読めない行を`None`で表して読み飛ばしていましたが、それでは、なぜ読めなかったのかが分かりません。そこで今回は、「失敗を、呼び出し側が判断に使える情報として渡すには、どうすればよいか」という問いを考えます。

Rustには、例外という仕組みがありません。その代わりに、失敗する可能性のある関数は、`Result<T, E>`という型の値を返します。この値は、成功したときの値か、失敗したときの値か、どちらか一方を持っています。失敗も普通の戻り値として返されるので、関数のシグネチャを見るだけで、「この関数は失敗する可能性があるか」「失敗するとしたら、どんな失敗か」が分かります。また、`?`という演算子を使えば、失敗をそのまま呼び出し元へ渡す処理を、たった一文字で書けます。

Python・Ruby・Javaの例外に慣れている人は、最初のうち、書く量が増えたように感じるかもしれません。その代わりに、どこで失敗が起きて、どこでそれが処理されるのかが、コードの上にはっきり残ります。この回では、その見返りがどんなものなのかを、具体的に確かめていきます。

この本文も、授業中の参照と授業後の自習を兼ねています。各節のコード例は、そのまま単独でコンパイルして実行できるようにしてあります。授業の時間配分は次のとおりです。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 入力の不正、入出力の失敗、プログラムの不具合を区別し、それぞれ `Result` と `panic!` のどちらで扱うか決められる。
- `?` の動きを、`match` と `From::from` に展開して説明できる。
- 呼び出し側が必要とする情報（行番号、種類、原因）を持つエラー型を設計できる。
- 利用者向けの表示（`Display`）と開発者向けの表示（`Debug`）を分けられる。
- 不正な行で止める方針と、集めて続ける方針を、要件に応じて選べる。

## 1. 失敗には三種類ある

失敗の扱い方を考える前に、そもそもどんな失敗が起こりうるのかを整理しておきます。ログを読む処理で起こりうる失敗を並べてみると、それらは、性質の違う三つの種類に分かれます。

![失敗には三種類あるの表（列：種類・例・原因の所在・Rustでの扱い）](figures/tables/table-02.png)

表の上の二つ、入力の不正と入出力の失敗は、プログラムがまったく正しくても起こるものです。利用者が間違ったファイルを渡してしまうことは、十分に想定できる範囲の出来事で、そのときプログラムは、何が起きたのかを報告して、適切に終わるべきです。ですから、これらは`Result`で返して、どう対応するかの判断を呼び出し側に任せます。

これに対して、三つ目のプログラムの不具合は、起きてしまったら、コードそのものを直すべき事態です。もしそのまま処理を続けると、壊れた状態のまま、誤った結果を出してしまうかもしれません。`panic!`は、その場で処理を止めて、どこで前提が崩れたのかを表示します。

最初の二つの失敗は、どこで起きたのかによって、さらに分けて考えることができます。ファイルを読むときに起きる失敗と、読み込んだ行を解析するときに起きる失敗です。この回では、それぞれの境界ごとに、別々の型で失敗を返すようにします。

![入力の失敗を、発生した境界で区別する。パスから読む：read_to_string → io::Error。各行を解析する：parse_text → 行番号付きParseError。呼び出し元へ返す：LoadError::Io / LoadError::Parse](figures/input-boundary.png)

図1：失敗は、それが発生した境界（ファイルの読み込み、行の解析）ごとに型を分けて返す。

## 2. `Result` は値、例外は制御の流れ

1章で、入力の不正や入出力の失敗は`Result`で返す、と書きました。では、その`Result`とは何でしょうか。実は、`Result<T, E>`は、標準ライブラリで次のように定義されている、普通の`enum`です。

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

第4回で見た`Option`と同じように、特別な仕組みではなく、ただの`enum`だという点が大切です。失敗する可能性のある関数は、これを戻り値として返します。そして、呼び出す側は、`match`を使って、成功と失敗の両方の場合を書きます。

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

比較のために、Pythonで同じことを書くとどうなるかを見てみましょう。Pythonでは、失敗は例外として、関数の外へ飛び出していきます。そして、そのことは、関数のシグネチャには現れません。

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

このコードで、`summarize`の部分だけを読んでも、この関数が`ValueError`を投げる可能性があることは分かりません。そして、その例外を捕まえる`try`がどこにあるのかは、関数の呼び出しの連鎖をさかのぼって探さなければなりません。

例外と`Result`とで、失敗が呼び出し元へ戻る道筋を図で比べてみます。

![Pythonでは、parse_levelが投げた例外は、シグネチャに失敗が現れないsummarizeを飛び越えて、呼び出し元のtryまで戻る。Rustでは、parse_levelがErrを値として返し、途中の関数も戻り値の型にResultが現れ、呼び出し元はmatchでOkとErrを分ける。](figures/exception-vs-result.png)

図2：例外は途中の関数を飛び越えて、捕まえる場所へ戻る。`Result` は値として一段ずつ返り、どの関数の型にも現れる。

Javaの検査例外（checked exception）は、この問題に対する一つの答えでした。`throws IOException`のように、投げる可能性のある例外をシグネチャに書かせ、それを捕まえるか、さらに宣言するかを、コンパイラが強制します。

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

ただ、Javaでは、検査例外と非検査例外とで扱いが分かれていたり、ラムダ式の中では検査例外が書きにくかったりする事情があり、非検査例外に寄せた設計も広く使われています。これに対してRustの`Result`は、検査例外が持っていた「シグネチャに現れる」という性質を持ちながら、あくまでただの値です。そのため、変数に入れたり、`Vec`に集めたり、クロージャから返したり、といった操作が、ほかの値と同じように普通にできます。

## 3. `unwrap`・`expect`・`panic!` を使う場所

`Result`の値を受け取ったら、いつも`match`で両方の場合を書かなければならないのでしょうか。実は、もっと短く値を取り出す方法もあります。ただし、それには使ってよい場所と、使ってはいけない場所があります。

`Result`や`Option`から値を取り出す、一番短い方法は`unwrap`です。値が`Err`や`None`だったときには、パニックを起こします。`expect`も同じ動きをしますが、パニックしたときに表示するメッセージを、自分で指定できます。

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

これらをどこで使ってよいかの基準は、1章で見た三つの分類そのものです。もし失敗したら、それはプログラムの誤りだ、と言える場所では`expect`を使い、なぜ失敗しないと言えるのかを、メッセージに書いておきます。一方、外部の入力や実行環境に由来する失敗に対しては、使いません。

よくある誤解は、`unwrap`を「とりあえず動かすための仮の書き方」だと思い込むことです。仮のつもりで書いた`unwrap`は、そのまま残ってしまい、本番でパニックを起こします。ただし、テストコードの中では、`unwrap`を使って構いません。失敗すれば、それはテストの失敗として報告されるからです。

次に`panic!`です。こちらは、前提が崩れたことを検出したときに、自分で呼び出します。また、`assert!`は、「条件が偽ならパニックする」の省略形で、関数が前提としていることを書くのに使います。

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

もっとも、この「空のスライスは渡さない」という約束を、`Result`で表す設計も考えられます。空の入力が、利用者のデータから普通に来うるのであれば`Result`に、呼び出し側のコードだけがそれを渡しうるのであれば`assert!`に、というように、ここでも1章の分類に沿って決めます。

## 4. `Option` と `Result` を行き来する

第4回では、値がないことを`Option`で表しました。今回の`Result`と、この`Option`とは、よく似ていますが、表しているものが違います。`Option<T>`は「値がないかもしれない」ことを表し、`Result<T, E>`は「失敗したかもしれない、そしてその理由は`E`である」ことを表します。ですから、値がないことが失敗に当たるような場面では、`Option`を`Result`に変換して、理由を付け加えます。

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

このコードに出てくる`ok_or`と`ok_or_else`の違いは、失敗の値を作るタイミングにあります。`ok_or(format!(..))`と書くと、成功したときにも、失敗用の文字列を作ってしまいます。作るのに手間がかかる値であれば、失敗したときにだけ動くクロージャを渡す`ok_or_else`を使います。

`Result`の中身を変換するメソッドも、いろいろとそろっています。

![Option と Result を行き来するの表（列：メソッド・変えるもの・使いどころ）](figures/tables/table-03.png)

表のうち、よく使うものを実際に組み合わせてみると、次のようになります。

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

ここまでで、`Result`を`match`で扱う方法や、メソッドで変換する方法を見てきました。しかし、失敗したらそのまま呼び出し元へ返したい、という処理を毎回`match`で書くのは大変です。そこで登場するのが、`?`演算子です。

`?`は、「値が`Ok`なら中身を取り出して処理を続け、`Err`なら関数からその失敗を返す」という`match`の省略形です。この二つの経路を、図で確かめておきます。

![?で成功と失敗の経路を読む。Resultを受け取る：Ok(value) または Err(error)。Okなら次へ進む：値を使って解析・集計を続ける。Errなら関数から戻る：必要な型へ変換して原因を渡す](figures/result-flow.png)

図3：`?` の二つの経路。`Ok` なら値を取り出して次の行へ、`Err` なら変換して関数から戻る。

`?`を使った書き方と、それを展開した`match`の書き方を並べると、次のようになります。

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

展開した形の中にある`From::from(e)`が、実は重要です。`?`は、失敗を返す前に、その失敗を、関数の戻り値の失敗型に変換しているのです。この変換の仕組みは、7章で使います。

`?`には、使える場所の制限もあります。戻り値が`Result`（または`Option`）の関数の中でしか使えないのです。たとえば、戻り値が`u32`の関数の中で使うと、E0277というエラーになります（[rejected.rs](../examples/diagnostics/rejected.rs)）。失敗を返そうにも、返す先がないからです。

また、`Option`を返す関数の中では、`Option`の値に`?`を使えます。値が`None`なら、関数から`None`が返ります。ただし、`Result`を返す関数の中で、`Option`の値に`?`を使うことはできません。その場合は、4章で見た`ok_or`で理由を付けて`Result`にしてから、`?`を使います。

## 6. 呼び出し側が判断できるエラー型

ここまでの例では、失敗の型として、主に`String`を使ってきました。たしかに`String`なら書くのは簡単です。しかし、受け取った呼び出し側は、その文字列を読むことしかできません。たとえば「何行目で失敗したのか」を知りたくても、文字列をもう一度解析し直すしかないのです。そこで、`logsum`では、行番号と失敗の理由を持つ構造体`ParseError`を使います。ここでは、まず`Display`と`Error`のtraitを手で実装して、その仕組みを確かめておきます。10章では、それを`thiserror`のderiveに置き換えます。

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

このコードでは、`Debug`と`Display`の両方を用意しています。この二つは、役割を分けて考えます。`Display`は、エラーメッセージとして利用者に見せる文章です。一方、`Debug`は、デバッグをするときや、テストが失敗したときの表示に使うもので、値の構造がそのまま見えるようになっています。

失敗の種類が複数あるときは、第4回で学んだ`enum`を使います。`logsum`の`LoadError`も、ファイルの読み込みに失敗した場合と、解析に失敗した場合とを区別しています。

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

エラー型を`enum`にした効果が現れるのは、失敗の種類を後から追加したときです。たとえば、`LoadError`に`Encoding`という種類を足すと、それを扱っていない`match`が、すべてコンパイルエラー（E0004）になります（[non_exhaustive.rs](../examples/diagnostics/non_exhaustive.rs)）。第4回で見た網羅性の検査が、ここでも働くわけです。例外の`catch`の漏れは、実行してみるまで分かりませんが、`enum`の扱い漏れは、コンパイルの時点で見つかります。

`LoadError`の構造と、それを受け取った呼び出し側にできることを図にまとめておきます。

![LoadErrorは、io::Errorを包むIoと、行番号を持つParseErrorを包むParseの二種類を持つ。呼び出し側は、Displayで利用者向けの文章を出し、sourceで包んだ元のエラーをたどり、matchで種類ごとに次の行動を選べる。種類を足すと、未対応のmatchがコンパイルエラーになる。](figures/load-error-enum.png)

図4：エラー型を `enum` にすると、呼び出し側は文字列を読み解くのではなく、種類で判断できる。

また、失敗の型はシグネチャで一つに決まっているので、関数の途中で別の型の`Err`を返そうとすると、E0308というエラーになります（[mismatched_err.rs](../examples/diagnostics/mismatched_err.rs)）。

## 7. `From` と `?` で失敗の型をつなぐ

6章で、失敗の種類ごとにエラー型を作りました。しかし、ここで一つ問題が出てきます。ファイルを読んで解析する関数の中では、`read_to_string`は`io::Error`を返し、`parse_text`は`ParseError`を返します。ところが、この関数自身の失敗の型は`LoadError`です。型が違う失敗を、どうやって一つの関数の失敗としてまとめればよいのでしょうか。

ここで役に立つのが、5章で見た、`?`が展開されたときに呼ばれる`From::from`です。`From<io::Error> for LoadError`と`From<ParseError> for LoadError`の二つを実装しておけば、`?`がこの変換を自動で行ってくれるので、どちらの失敗にも`?`を使えるようになります。

![関数の中で発生するio::ErrorやParseErrorは、?を通るときにFrom::fromで関数の失敗型LoadErrorへ変換されて返る。From実装がない組み合わせはE0277になる。](figures/from-conversion.png)

図5：`?` は `Err(e)` を `Err(From::from(e))` にして返す。変換先は関数の戻り値の型で決まる。

実際のコードは次のとおりです。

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

もし`From`を実装していない型に`?`を使うと、「`?` couldn't convert the error to `LoadError`」という、E0277のエラーになります（[missing_from.rs](../examples/diagnostics/missing_from.rs)）。

`From`による変換は自動で行われるので便利ですが、その分、文脈が足りなくなることがあります。たとえば、`io::Error`の「No such file or directory」というメッセージには、どのファイルが見つからなかったのかが含まれていません。こうした文脈を足したいときは、`map_err`を使って、明示的に包み直します。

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

ここまでで、関数の中で起きた失敗を、呼び出し元へ伝えていく方法を見てきました。では、失敗を伝えていった先の、一番外側にある`main`では、どうすればよいのでしょうか。

実は、`main`も`Result`を返すことができます。`fn main() -> Result<(), E>`と書くと、`Err`が返ったときに、`E`の`Debug`表示が標準エラーに出力され、プログラムは終了コード1で終わります。

<!-- standalone -->
```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let n: u32 = "42".parse()?; // main の中でも ? が使える
    println!("n = {n}");
    Ok(())
}
```

この方法は手軽ですが、欠点もあります。表示が`Debug`なので、利用者にとっては読みにくいですし、終了コードも1しか選べません。失敗の種類ごとに終了コードを変えたり、`Display`で表示したりしたいときは、`std::process::ExitCode`を返すようにします。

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

このように、`main`そのものは短く保っておき、処理の本体を`run`のような関数に移して、そちらに`Result`を返させる形は、CLIでよく使われます。こうすると、`main`の役目は、受け取った失敗を、表示と終了コードに変換することだけになります。動作例の[exit_code](../examples/demo/src/bin/exit_code.rs)は、この形に、`source()`をたどって原因の連鎖を表示する処理を加えたものです。第8回のCLIも、この形で作ります。

ライブラリとCLIとで、エラーの扱いの役割がどう分かれるのかを、図にまとめておきます。

![ライブラリはthiserrorで定義した型付きのエラーを返し、呼び出し側が種類で分岐できるようにする。CLIのmainはanyhowで文脈を足し、利用者向けのメッセージを標準エラーに出して終了コード1で終わる。](figures/error-layers.png)

図6：ライブラリは「何が起きたか」を型で返し、CLI は「何をしようとしていたか」を足して人に伝える。

## 9. 不正な行で止めるか、集めて続けるか

エラー型の設計と、失敗の伝え方が分かったところで、少し視点を変えて、設計の方針について考えます。ファイルの途中に不正な行があったとき、プログラムはどうふるまうべきでしょうか。取りうる方針は、大きく二つあります。

二つの方針を並べると、次のようになります。

- 止める（strict）：最初の不正な行が見つかった時点で処理をやめ、その行を報告する。結果を使うのは、すべての行が正しかったときだけ。
- 集めて続ける（lenient）：正しい行は使い、不正な行は一覧にまとめて報告する。

止める方針で、2行目が不正だった場合の動きを、図で確かめておきます。

![不正行を正常な結果へ混ぜない。1行目：INFO|ok：成功したレコード。2行目：BAD|x：行番号2とunknown level。関数全体の結果：Err。途中結果を全件成功とはしない](figures/strict-policy.png)

図7：止める方針（`Policy::Stop`）。2行目が不正なら、1行目が正しくても全体は `Err` になる。

二つの方針のうち、どちらが正しいということはなく、要件によって決まります。`logsum`では、呼び出す側が`Policy::Stop`と`Policy::Skip`のどちらかを選べるようにしていて、CLIでは`--skip`を付けたときに続ける方針になります。たとえば会計の集計であれば、一行でも読めない行があるのに合計を出してしまうのは危険です。一方、アクセスログの概況を見たいのであれば、壊れた行は飛ばして、全体の傾向を見るほうが役に立ちます。気をつけたいのは、方針を決めないまま書き始めてしまうことです。そうすると、「不正な行は黙って飛ばす」という、たいていの場合は望ましくない、三つ目の方針になりがちです。

止める方針は、`Result`のイテレータを`collect`するだけで書けます。`Iterator<Item = Result<T, E>>`を`Result<Vec<T>, E>`に集めると、最初の`Err`が出たところで反復を止めて、その`Err`を返してくれるのです。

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

このコードの`partition`の後にある`unwrap`は、直前の`is_ok`で成功と失敗とを分けたばかりなので、失敗することはありません。これは、3章で見た「失敗しないと言える場所」の例になっています。動作例の[policies](../examples/demo/src/bin/policies.rs)では、`logsum`の`parse_text`を、二つの方針で呼び比べています。

## 10. `Box<dyn Error>` と外部クレート

ここまでは、失敗の種類ごとに`enum`を定義して、型をきちんと残す方法を見てきました。しかし、アプリケーションの一番外側では、失敗の種類ごとに`enum`を定義するのが、重すぎることもあります。そういうときに使えるのが、`Box<dyn std::error::Error>`です。これは、「`Error`を実装した、何らかの型」を入れておける箱で、`?`は、多くのエラー型を、この箱へ自動で変換してくれます。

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

便利な反面、この箱に入れてしまうと、呼び出す側は`match`で失敗の種類を分けられなくなります。そのため、ライブラリとして公開する関数は具体的な`enum`を返し、アプリケーションの`main`に近い層で`Box<dyn Error>`にまとめる、という分担が一般的です。動作例の[boxed_error](../examples/demo/src/bin/boxed_error.rs)では、配布コードの`ParseError`と組み合わせた例を動かせます。

実務では、この二つの役割を、外部のクレートを使って書くことが多く、`logsum`でもそうしています。今回から、`Cargo.toml`に二つの依存を追加します。

```toml
[dependencies]
anyhow = "=1.0.105"
thiserror = "=2.0.21"
```

版の指定に`=`を付けているのは、「この版だけを使う」という意味です。この講座では、受講者全員が同じ版を使って同じ結果を得られるように、版を固定しています。実務のライブラリであれば、`"2.0"`のように範囲で指定しておき、実際に使う版は`Cargo.lock`で固定するのが普通です。なお、`cargo build --locked`は、`Cargo.lock`と食い違う解決が必要になったときに失敗します。

二つのクレートの役割を、表にまとめておきます。

![Box<dyn Error> と外部クレートの表（列：クレート・使う側・役割・logsum での場所）](figures/tables/table-04.png)

表のとおり、`thiserror`はライブラリの側で、エラー型に必要な実装を自動で付けるために使います。`thiserror`を使って書いた`logsum`のエラー型は、次のとおりです。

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

型の定義の上や中に付いている属性が、それぞれどんなコードを生成しているのかを、6章と7章で手で書いたものと対応させて、表にまとめます。

![Box<dyn Error> と外部クレートの表（列：属性・生成されるもの・第6・7節で手で書いたもの）](figures/tables/table-05.png)

この表から分かるように、deriveが生成しているのは、手で書いた場合と同じ、普通のRustのコードです。一度手で書いておくと、deriveが何をしているのかを読み取れるようになります。よくある誤解は、`thiserror`を使うと、例外のような特別な仕組みが入り込むと思い込むことです。`LoadError`は相変わらず、`Result`の`Err`に入る普通の値で、`match`で種類を分けることもできます。

ところで、このコードの`Io`の種類には、7章で手で書いた版にはなかった`path`というフィールドを持たせています。7章の最後でも触れたとおり、`io::Error`の表示は「No such file or directory (os error 2)」のようになっていて、どのファイルだったのかが含まれません。複数のファイルを読むCLIでは、どのファイルで失敗したのかが分からないと、利用者は対処のしようがありません。そこで、`io::Error`を`?`でそのまま変換するのではなく、`map_err`で`path`を足してから返すようにしています。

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

一方、CLIの側の`main`は、`anyhow::Result<()>`を返します。ライブラリが返す`LoadError`は、`?`によって`anyhow::Error`に変換され、そこに`with_context`で、「何をしようとしていたのか」という文脈が一段足されます。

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

ファイルが見つからなかったときには、次のように表示されます。`anyhow`は、`main`から返された`Err`を、文脈と`source()`の連鎖をたどって表示し、終了コード1で終わります。

```text
Error: absent.log の集計に失敗しました

Caused by:
    0: absent.log を読めません
    1: No such file or directory (os error 2)
```

表示の一行目が、`with_context`で足した文脈です。その下の`0:`が`LoadError::Io`の表示で、`1:`が、`#[source]`でつないだ`io::Error`の表示です。このように表示されることで、利用者は、「どのファイルを」「なぜ」読めなかったのかを、一度に読み取れます。

ここまで読むと、それならライブラリの関数も最初から`anyhow::Error`を返せばよいのでは、と思うかもしれません。そうしない理由も、ここにあります。`anyhow::Error`に入れてしまうと、呼び出す側は、`match`で`Io`と`Parse`とを分けられなくなるのです。第9回で複数のファイルを並行して読むときに、`LoadError::Io { path, .. }`から失敗したファイル名を取り出すのは、型が残っているからこそできることです。

## 11. Rubyの例外と、Rustの `Result`

ここで、もう一度、ほかの言語と比べておきます。今度はRubyです。Rubyでは、`begin`/`rescue`で例外を捕まえ、`retry`や`ensure`で後始末をします。そして、どのメソッドが何を投げるのかは、ドキュメントを読むか、実行して確かめるしかありません。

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

このコードの`load`は、`parse_line`が投げた例外を、そのまま外へ通しています。結果としては、Rustの`parse_text`が`Policy::Stop`のときに最初の`Err`を返すのと、同じ動きです。違いは、Rustでは`parse_text`のシグネチャに`Result<Parsed, ParseError>`と書かれていて、呼び出す側がその`Err`を扱わないと、コンパイルが通らない点です。もし`Result`を受け取ったまま何もしないと、`unused_must_use`という警告が出ます。

## 12. 配布コードを読む：logsum に `error` と `parse` を足す

ここからは、この回の演習の話に移ります。第4回の`logsum`では、読めない行を`None`で表して、数えたうえで読み飛ばしていました。今回は、`error` moduleと`parse` moduleを足して、読めなかった理由を型で返すようにします。不正な行で止めるか続けるかは、9章で見たとおり、呼び出す側が`Policy`で選びます。完成例は、[solutions/reference/src/parse.rs](../solutions/reference/src/parse.rs)と[error.rs](../solutions/reference/src/error.rs)にあります。その中に出てくる名前と役割を、表にまとめておきます。

![配布コードを読む：logsum に error と parse を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-06.png)

この中で中心になるのは、`parse_text`です。その中心部分は、一行を解析した結果と方針との組に対する`match`になっています。

```rust
match (parse_line(line, index + 1), policy) {
    (Ok(record), _) => parsed.records.push(record),
    (Err(error), Policy::Stop) => return Err(error),
    (Err(error), Policy::Skip) => parsed.rejected.push(error),
}
```

このように、組（タプル）に対して`match`すると、二つの条件の組み合わせが一覧として並び、もし扱い漏れがあればE0004になります。`if policy == Policy::Stop { ... }`のように書くよりも、どの組み合わせのときに何をするのかが、読み取りやすくなります。

それぞれの関数で、よくある誤りも見ておきます。

`parse_line`でよくある誤りは、`line.split('|')`で、全部の区切りで分けてしまうことです。こうすると、メッセージの中に`|`が含まれている行（`WARN|a|b`）で、メッセージが`a`だけになってしまいます。第3回の`split_line`と同じく、最初の区切りだけで分ける`split_once`を使います。

`parse_text`でよくある誤りは、行番号を0から数えてしまうことと、空行や注釈行を行番号の数から外してしまうことです。`enumerate`は0から数え始めるので、`i + 1`にします。また、読み飛ばす行も、行番号としては数えます。表示される行番号がエディタの行番号と一致しないと、利用者は、どの行を直せばよいのか分からなくなってしまいます。テスト`stop_policy_returns_first_error`が、この誤りを見つけます。

行の分け方にも、落とし穴があります。Windowsで作られたファイルは、行末が`\r\n`になっています。`str::lines`は、`\n`と`\r\n`の両方を行末として扱うので、メッセージの末尾に`\r`が残ることはありません。ところが、`split('\n')`で分けてしまうと、各行の末尾に`\r`が残り、さらに最後に空の要素が一つ増えてしまいます。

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

`load`でよくある誤りは、`fs::read_to_string(path)?`と書いて、`io::Error`をそのまま返そうとすることです。`LoadError`には`From<io::Error>`が実装されていないので、これはE0277で拒否されます。`From<io::Error>`を足してコンパイルを通す、という直し方もありますが、そうするとファイル名が失われてしまいます。10章で見たとおり、`map_err`で`path`を足すのが正しい直し方です。

動作例は、次のように実行します。

```sh
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml -- shared/data/invalid.log --skip
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml -- shared/data/invalid.log
cargo run --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.toml --bin exit_code -- absent.log
echo $?
```

動作例には、本文の節に対応する実行プログラムが四つ用意してあります。

![配布コードを読む：logsum に error と parse を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-07.png)

表で参照しているもの：[option_result](../examples/demo/src/bin/option_result.rs)、[exit_code](../examples/demo/src/bin/exit_code.rs)、[policies](../examples/demo/src/bin/policies.rs)、[boxed_error](../examples/demo/src/bin/boxed_error.rs)

## 13. テストは何を確かめているか

演習の目標となるテストも見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs)の10件は、それぞれ違う誤った実装を見つけるために選んであります。また、第3回と第4回のテストは、`tests/lesson03.rs`と`tests/lesson04.rs`に残してあります。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-08.png)

この中の`default_policy_is_stop`は、既定の方針という、「要件として決めたこと」を、テストとして固定しておくためのものです。続ける方針は便利ですが、利用者が気づかないうちに、壊れた行を読み飛ばしてしまいます。既定の方針を止めるほうにしておけば、続けたい利用者は、`--skip`を付けるという明示的な選択をすることになります。9章で、方針を決めないまま書き始めると「黙って飛ばす」方針になりがちだ、と書いたことへの、一つの答えです。

## 14. 演習・事後課題・設計課題

最後に、この回で取り組む課題をまとめておきます。

授業内の演習の内容は、この回の最後の[演習問題](#演習問題)にあります。`starter`の初期状態では、`cargo check`は成功し、`requirements`のテストは0件成功・6件失敗・4件保留になります。`error.rs`のエラー型はすでに配布してあり、`parse.rs`の三つの関数が`todo!`になっています。

```sh
cd lectures/05-error-handling/exercises/starter
cargo test --locked parse_line_reports_reason_and_line
```

診断の例は四つ用意してあります。各ファイルの先頭のコメントに答えがあるので、予想を書いてから開くようにします。四つのファイルがそれぞれどの規則に関係しているのかは、次の表のとおりです。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-09.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[missing_from.rs](../examples/diagnostics/missing_from.rs)、[non_exhaustive.rs](../examples/diagnostics/non_exhaustive.rs)、[mismatched_err.rs](../examples/diagnostics/mismatched_err.rs)

診断は、次のようにまとめて確かめられます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、注釈行、既定の方針、`From`による変換、続ける方針、についてのテストを通すことと、`ParseErrorKind`に種類を一つ足して、CLIの表示がどう変わるのかを記録することです。詳しくは[事後課題](../assignments/homework.md)にあります。

設計課題は、要求の文章だけを渡す演習です。複数のファイルを受け取り、一つが読めなくても残りを読み続け、失敗をパスと行番号付きで報告し、終了コードを0・1・2で分ける、という要求を、エラーの型と`main`の設計として形にしてもらいます。受け入れ条件は、バイナリを外から起動して、その出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分で書くテストは、すべて自分で決めます。手順と評価の観点は、[設計課題の説明](#設計課題)にあります。

## 15. まとめと次回

この回で学んだことを、次の三つにまとめて振り返っておきます。

- 外部の入力と環境に由来する失敗は `Result` で返し、自分のコードの誤りは `panic!` で止める。
- `?` は `match` と `From::from` の省略形。失敗の型をつなぐには `From` を実装し、文脈を足すには `map_err` を使う。ライブラリは `thiserror` で型を残し、アプリケーションは `anyhow` で文脈を足す。
- エラー型は、呼び出し側が判断に使う情報（種類、行番号、原因）を持たせて設計する。止めるか続けるかの方針は、要件として先に決める。

一方で、今回は扱わなかったこともあります。`anyhow`の`downcast_ref`による型の取り出し、パニックを捕まえる`catch_unwind`、`#[non_exhaustive]`属性を使った公開エラー型の拡張、`Error::provide`によるバックトレースの受け渡しなどは、発展的な内容なので、この講座では扱いません。

次回は、traitとジェネリクスを学びます。振り返ってみると、今回は、`Display`・`Error`・`From`という三つのtraitを自分の型に実装し、さらに`thiserror`にその実装を生成させました。`?`が`From`を呼び出すのも、`Box<dyn Error>`が`Error`を実装した型を受け取れるのも、すべてtraitの仕組みによるものです。次回は、これまで使う側だったtraitを、自分で定義する側に回ります。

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

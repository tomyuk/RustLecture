# 第8回 講義テキスト：アプリケーション構成と品質保証

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第3回から少しずつ育ててきた `logsum` は、第7回を終えた時点で、行の分解・型・解析・集計・出力先・抽出という六つの module を持つまでになりました。ところが、これだけの部品がそろっていながら、`logsum` はまだ固定の入力を集計して表示するだけで、利用者が引数でファイルや出力形式を選ぶことはできません。ここに機能を足していくと、そのたびに `main.rs` が膨らんでいき、どこを変えるとどこに影響が出るのかがだんだん見えにくくなっていきます。そこで今回は、「変更と検証を続けられるプロジェクトにするにはどうするか」という問いを立てて、プロジェクトの形そのものを整えます。

前半で扱うのは、コードの置き場所の話です。Rustでは、モジュールで名前の範囲を区切り、`pub` を付けて外から見える名前を選びます。何も付けなければすべて非公開で、公開したいものにだけ印を付ける、という考え方です。Pythonのアンダースコアの慣習や、Javaの `public`/`private` と比べると、公開の範囲をより細かく、しかもコンパイラが守ってくれる形で決められるところに特徴があります。

後半で扱うのは、品質を保つための仕組みの話です。依存関係の版をどう決めるか、三種類のテストをどう使い分けるか、ドキュメントをどう書くか、整形とLintをどう使うか、そしてそれらを誰の手元でも同じ結果で再現するにはどうするか、を順に見ていきます。他の言語ではそれぞれ別の道具を組み合わせることが多いのですが、Rustではこれらの多くがCargoという一つの道具にまとまっています。

この本文は、授業中に参照するためのものであると同時に、授業後に自分で読み返して復習するためのものでもあります。各節に載せたコード例は、どれも単独でコンパイルして実行できるようにしてあります。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- package・crate・module の違いを説明し、ファイルとモジュールの対応を読める。
- `pub`・`pub(crate)` と再公開で、公開APIと内部実装を分けられる。
- 依存の版の書き方、`Cargo.lock`、feature の役割を説明できる。
- 単体テスト・統合テスト・ドキュメントテストを、確かめたい入口に応じて使い分けられる。
- `clap` の derive で引数を宣言し、終了コードの約束をテストで固定できる。
- 整形・Lint・テストを、手順として再現できる形にまとめられる。

## 1. package・crate・module

コードの置き場所を考えるには、まずRustがコードをどんな単位で区切っているのかを知っておく必要があります。Rustには package・crate・module という三つの単位があり、大きいほうから順に入れ子になっています。それぞれが何で、`logsum` では何に当たるのかを表にまとめます。

![package・crate・moduleの表（列：単位・何か・今回の例）](figures/tables/table-02.png)

この入れ子の関係は、他の言語と比べると特徴がよくわかります。Pythonでは、ファイルを置けばそれだけで自動的にモジュールになり、ディレクトリに `__init__.py` を置けばパッケージになります。Javaでは、ディレクトリの構造とパッケージ名を一致させ、配布するときの単位は JAR になります。これに対してRustでは、ファイルを置いただけではモジュールになりません。親のモジュールに `mod parse;` と宣言を書いて、初めて `parse.rs` がモジュールの木に加わります。

この「宣言しないと存在しない」という規則は、最初のうちは手間に見えるかもしれません。けれどもその代わりに、`lib.rs` に並んだ `mod` 宣言を読めばクレートの構成がひと目でわかりますし、どこからも使われていないファイルがいつの間にか紛れ込む、ということも起きません。

## 2. モジュールの木とファイル

前の節で、モジュールは `mod` で宣言して初めて木に加わる、と述べました。では、その宣言の中身はどこに書くのでしょうか。実は、モジュールはファイルに分けて書いても、一つのファイルの中に書いても、同じ意味になります。本文の例は単独で実行できるようにしたいので、ここでは一つのファイルの中に書く形で見ていきます。

<!-- standalone -->
```rust
// 一つのファイルの中にモジュールを書く。ファイルに分けた場合と意味は同じ
mod model {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Level {
        Info,
        Error,
    }
}

mod parser {
    // super は親のモジュール（ここではクレートの根）
    use super::model::Level;

    pub fn parse_level(text: &str) -> Option<Level> {
        match text {
            "INFO" => Some(Level::Info),
            "ERROR" => Some(Level::Error),
            _ => None,
        }
    }
}

fn main() {
    // パスで呼ぶ：モジュール名::関数名
    println!("{:?}", parser::parse_level("ERROR"));
    println!("{}", parser::parse_level("INFO") == Some(model::Level::Info));
}
```

`mod model { .. }` と `mod parser { .. }` が、それぞれ一つのモジュールです。`parser` の中では、`use super::model::Level;` として、親のモジュール（ここではクレートの根）を経由して `model` の `Level` を取り込んでいます。`main` からは、`parser::parse_level` のように「モジュール名::関数名」というパスで呼び出しています。

同じモジュールをファイルに分けるときは、宣言を書く場所と、中身を探しにいくファイルとが、次の表のように対応しています。

![モジュールの木とファイルの表（列：宣言を書く場所・宣言・中身を探すファイル）](figures/tables/table-03.png)

配布コードは、十の module をすべて `src/` 直下のファイルに置いています。一つのファイルが数百行を超えてきたり、module の中にさらに区切りが欲しくなったりしたら、表の三行目の形でディレクトリに分けることになります。

では、その十の module はそれぞれどんな責任を持っているのでしょうか。入力から出力までの流れに沿って、境界を図にしました。

![入力から出力まで、責任の境界を読む。main / cli：引数の宣言と解析・終了コード。app：読み込み・集計・抽出・出力をつなぐ。parse / summary / query / output：判断の中身。入出力は引数で受け取る](figures/module-boundaries.png)

図1：配布コードのモジュールと、それぞれの責任。

図1のように、`main` と `cli` は引数の宣言と解析、そして終了コードを担当し、`app` は読み込み・集計・抽出・出力をつなぎます。そして `parse`・`summary`・`query`・`output` が判断の中身を受け持ち、入出力の相手はすべて引数で受け取るようになっています。

モジュールの中の名前を指すときのパスの書き方には、三つの出発点があります。`crate::` はクレートの根から、`super::` は親のモジュールから、`self::` は今いるモジュールからたどります。逆にいうと、パスを書かずに名前だけで呼べるのは、同じモジュールの中にある名前と、`use` で取り込んだ名前に限られます。兄弟のモジュールにある関数を名前だけで呼ぼうとすると、E0425 になります（[missing_path.rs](../examples/diagnostics/missing_path.rs)）。

## 3. 公開範囲：既定は非公開

モジュールの木の形がわかったところで、今度はその木のどこから何が見えるのか、という公開範囲の話に移ります。Rustでは、関数も型もモジュールも構造体のフィールドも、何も書かなければすべて非公開です。非公開の項目は、それを定義したモジュールと、その子孫のモジュールからしか見えません。公開範囲を広げるための書き方は、次の表のとおりです。

![公開範囲：既定は非公開の表（列：書き方・見える範囲）](figures/tables/table-04.png)

表の書き方のうち、よく使うものを一つの例にまとめてみます。

<!-- standalone -->
```rust
mod engine {
    pub struct Summary {
        pub info: usize, // フィールドも個別に pub が要る
        errors: usize,   // 非公開のフィールド
    }

    impl Summary {
        // 非公開のフィールドを読むためのメソッドを公開する
        pub fn errors(&self) -> usize {
            self.errors
        }
    }

    // クレートの中からは呼べるが、ライブラリの利用者には見えない
    pub(crate) fn summarize(lines: &[&str]) -> Summary {
        Summary {
            info: count(lines, "INFO"),
            errors: count(lines, "ERROR"),
        }
    }

    // engine の中だけで使う補助関数
    fn count(lines: &[&str], prefix: &str) -> usize {
        lines.iter().filter(|l| l.starts_with(prefix)).count()
    }
}

fn main() {
    let s = engine::summarize(&["INFO|a", "ERROR|b", "ERROR|c"]);
    println!("info={} errors={}", s.info, s.errors());
    // engine::count(..) は E0603、s.errors（フィールド）は E0616
}
```

この例では、`Summary` という構造体を `pub` にしていますが、フィールドについては `info` だけに `pub` を付け、`errors` は非公開のままにしています。その代わりに、`errors` を読むための `errors()` というメソッドを公開しています。`summarize` は `pub(crate)` なので、クレートの中の `main` からは呼べますが、このクレートをライブラリとして使う人からは見えません。`count` には何も付けていないので、`engine` の中でしか使えない補助関数になります。

この例で、`engine`の外にある`main`から何が見えるのかを図にまとめておきます。

![mod engineの中で、pub struct Summaryのpubなフィールドinfoと、pubなメソッドerrorsは外から見える。pub(crate)のsummarizeはクレート内のmainから呼べる。非公開のフィールドerrorsを外から読むとE0616、非公開の関数countを外から呼ぶとE0603になる。](figures/visibility-map.png)

図2：何も書かなければ非公開。外へ見せる項目ごとに `pub` を付け、見せる範囲を選ぶ。

もう一つ、`pub(super)` という書き方もあります。これは入れ子になったモジュールで、「親には見せるが、それより外には見せない」としたいときに使います。

<!-- standalone -->
```rust
mod engine {
    pub fn summarize(lines: &[&str]) -> usize {
        rules::errors(lines) // 子モジュールの pub(super) 関数は、親から呼べる
    }

    mod rules {
        // 親（engine）にだけ見せる。engine の外からは rules も errors も見えない
        pub(super) fn errors(lines: &[&str]) -> usize {
            lines.iter().filter(|l| l.starts_with("ERROR")).count()
        }
    }
}

fn main() {
    println!("{}", engine::summarize(&["ERROR|a", "INFO|b", "ERROR|c"]));
}
```

`rules::errors` は親の `engine` からは呼べますが、`engine` の外にある `main` からは、`rules` も `errors` も見えません。

こうした規則を破ったときにどうなるかは、診断例で確かめられます。非公開の関数を外から呼ぶと E0603 になり（[rejected.rs](../examples/diagnostics/rejected.rs)）、非公開のフィールドを外から読むと E0616 になります（[private_field.rs](../examples/diagnostics/private_field.rs)）。

ここで一つ注意しておきたいのは、構造体を `pub` にしても、フィールドは非公開のままだということです。そして、非公開のフィールドが一つでもあると、外からはその構造体を `Summary { .. }` のように直接組み立てることができなくなります。第4回で見たスマートコンストラクタは、まさにこの性質を利用して、検査を通った値しか作れないようにしていました。

他の言語でも、外から触ってほしくない名前を示す仕組みはあります。ただ、その仕組みがどこまで守られるかが言語によって違います。たとえばPythonでは、名前の先頭にアンダースコアを付けて「内部用」であることを示しますが、これはあくまで慣習にすぎません。

<!-- compare -->
```python
class Summary:
    def __init__(self) -> None:
        self.info = 0
        self._errors = 0  # 内部用という慣習。外からも読み書きできる

    def errors(self) -> int:
        return self._errors

s = Summary()
s._errors = 99  # 慣習に反するが、実行時には止まらない
print(s.errors())
```

最後の行の直前で `_errors` を外から書き換えていますが、実行時には何も止まりません。

Rubyの `private` は、メソッドの呼び出し方を制限する仕組みです。ただし、`send` を使えば外からでも呼べてしまいます。

<!-- compare -->
```ruby
class Engine
  def summarize(lines) = count(lines, "ERROR")

  private

  def count(lines, prefix) = lines.count { |l| l.start_with?(prefix) }
end

engine = Engine.new
p engine.summarize(%w[ERROR|a INFO|b])
begin
  engine.count(%w[ERROR|a], "ERROR")
rescue NoMethodError => e
  puts "private: #{e.class}"
end
p engine.send(:count, %w[ERROR|a], "ERROR") # send なら呼べてしまう
```

Javaの `private` は言語がきちんと守ってくれます。ただ、Javaでは何も書かないときの既定が package-private、つまり同じパッケージの中には公開される、という点に違いがあります。

<!-- compare -->
```java
class Main {
    public static void main(String[] args) {
        Engine engine = new Engine();
        System.out.println(engine.count("INFO")); // 同じパッケージなので呼べる
    }
}

class Engine {
    int count(String level) { // 修飾子なし：同じパッケージに公開される
        return level.length();
    }
}
```

これに対してRustの既定は「モジュールの中だけ」なので、Javaの既定よりさらに一段狭い範囲から始まることになります。何も考えずに書いたものは外に漏れない、というのがRustの出発点です。

## 4. `use` と再公開

公開範囲を決められるようになると、次に気になるのは、公開した名前を利用者にどう見せるかです。ここで登場するのが `use` と `pub use` です。`use` は、長いパスに短い名前を付けて、今のモジュールに取り込むためのものでした。`pub use` は、そうして取り込んだ名前を、さらに外へ向けて公開し直すもので、これを再公開と呼びます。再公開を使うと、内部の構成と、外に見せる名前とを分けて考えられるようになります。

![内部の構成と、公開する名前を分ける。module（pub mod）：line / model / parse / summary / query / output / app。lib.rsの再公開（pub use）：Record・Level・Summary・Parsed・Policy・ParseError。module内の非公開：output::escape などの補助関数](figures/public-api.png)

図3：内部のモジュールは非公開のまま、`lib.rs` で必要な名前だけを公開する。

図3のように、内部のモジュールの構成はそのままにしておき、`lib.rs` で必要な名前だけを再公開します。小さな例で見てみます。

<!-- standalone -->
```rust
mod model {
    #[derive(Debug)]
    pub struct Record {
        pub message: String,
    }
}

mod parser {
    use crate::model::Record; // crate:: はクレートの根から

    pub fn parse(line: &str) -> Record {
        Record { message: line.to_string() }
    }
}

// 再公開：利用者は api::Record と書ける。model という内部の名前を知らなくてよい
pub mod api {
    pub use crate::model::Record;
    pub use crate::parser::parse;
}

fn main() {
    let record: api::Record = api::parse("INFO|起動");
    println!("{}", record.message);
}
```

利用者は `api::Record` や `api::parse` と書くだけで済み、`Record` が本当は `model` というモジュールにある、という内部の事情を知らなくて構いません。

配布コードの `lib.rs` もこの考え方で書かれています。各 module を `pub mod` で公開したうえで、よく使う型は `pub use model::{Level, Record};` のようにしてクレートの根へ再公開しています。利用者は `logsum::Record` と書けばよく、`Record` が `model` にあることを知る必要はありません。後で `model` を `types` に改名することになっても、`pub use` の一行を直せば、利用者のコードは一切変えずに済みます。

もっとも、それなら module まで `pub` にする必要はないのでは、と思うかもしれません。配布コードで module も `pub` にしているのは、講座の各回のテスト（`tests/lesson03.rs` など）が、それぞれの段階の関数を直接呼び出す必要があるからです。他人に配るライブラリであれば、`pub mod` を `mod` に戻して、入口を再公開した名前だけに絞るという選択もあります。どちらがよいかは、この回の設計課題で比べてもらいます。一方で、`output.rs` の `escape` はJSON用の補助関数なので、`pub` を付けていません。それでも同じファイルの中の `#[cfg(test)] mod tests` からは呼べるので、`escape` の単体テストはそこに置いてあります。

`use` を書いたときによく出会うエラーも見ておきます。`use` のパスが存在しない名前を指していると、E0432 になります（[unresolved_import.rs](../examples/diagnostics/unresolved_import.rs)）。ファイルは作ったのに、親に `mod` 宣言を書き忘れた場合にも、同じエラーになります。第1節で見た「宣言しないと存在しない」という規則が、ここで顔を出すわけです。

`use` の書き方には、いくつかの慣習もあります。関数を使うときは親のモジュールまでを取り込んで `parser::parse_text(..)` のように呼び、型を使うときは型そのものを取り込んで `Record` と書くことが多いです。こうしておくと、関数がどこから来たのかが呼び出し側でわかり、型の名前のほうは短く保てるからです。そのほかの書き方として、複数の名前をまとめて取り込む形や、trait のメソッドだけを使いたいときの形を例に挙げておきます。

<!-- standalone -->
```rust
// 複数の名前をまとめて取り込む。self はそのモジュール自身
use std::collections::{self, HashMap};
use std::fmt::Write as _; // trait のメソッドだけを使いたいときは、名前を _ にする

fn main() {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    *counts.entry("INFO").or_insert(0) += 1;
    let ordered: collections::BTreeMap<_, _> = counts.into_iter().collect();

    let mut text = String::new();
    write!(text, "{ordered:?}").unwrap(); // fmt::Write の write_str を使う
    println!("{text}");
}
```

`use std::collections::{self, HashMap};` の `self` は、`collections` というモジュール自身を指します。そのため、`HashMap` は名前だけで、`BTreeMap` は `collections::BTreeMap` と書けるようになります。`use std::fmt::Write as _;` は、`write!` マクロが内部で呼ぶ `fmt::Write` のメソッドを使えるようにしつつ、`Write` という名前そのものは取り込まない書き方です。`io::Write` など、同じ名前の別の trait とぶつかるのを避けられます。

## 5. ライブラリとCLIを分ける

モジュールと公開範囲の道具がそろったので、これを使って `logsum` 全体をどう分けるかを考えます。一つの package の中に `src/lib.rs` と `src/main.rs` の両方を置くと、ライブラリ crate とバイナリ crate が一つずつできます。このとき、バイナリの側からライブラリを使うには、外部のクレートを使うときと同じように、`logsum::app::run` と書いて呼び出します。なお、package の名前に `-` が含まれている場合は、コードの中では `_` に読み替えます。たとえば `log-summary` という package なら、コードでは `log_summary` と書きます。

こうして二つに分けることの利点は、判断の中身をすべてライブラリの側に置けることです。そうすると `main` に残るのは、引数を読む、標準出力を確保する、結果を終了コードに変える、という、外の世界とつなぐための仕事だけになります。ライブラリの関数は引数を与えて戻り値を調べるだけで確かめられるので、テストもずっと書きやすくなります。この形を小さく写したのが次の例です。

<!-- standalone -->
```rust
use std::io::{self, Write};
use std::process::ExitCode;

// ライブラリ側：入出力の相手を引数で受け取る。テストでは Vec<u8> を渡せる
fn run(lines: &[&str], out: &mut dyn Write) -> io::Result<usize> {
    let errors = lines.iter().filter(|l| l.starts_with("ERROR")).count();
    writeln!(out, "ERROR={errors}")?;
    Ok(errors)
}

// main 側：本物の標準出力を渡し、結果を終了コードにするだけ
fn main() -> ExitCode {
    let mut buffer = Vec::new();
    run(&["ERROR|a"], &mut buffer).unwrap(); // テストと同じ形で確かめられる
    assert_eq!(buffer, b"ERROR=1\n");

    match run(&["INFO|a", "ERROR|b"], &mut io::stdout()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
```

`run` は、出力の相手を `&mut dyn Write` という引数で受け取っています。`main` の前半では、そこに `Vec<u8>` を渡して、書かれた中身をそのまま比べています。テストで確かめるときと同じ形です。後半では、本物の標準出力を渡し、結果を `ExitCode` に変えているだけです。

テストの中には、関数を呼ぶだけでは足りず、出来上がった実行ファイルそのものを起動して確かめたいものもあります。統合テストから実行ファイルを起動する部分は、標準ライブラリの `std::process::Command` で書けます。次の例では、自分自身ではなく、どの環境にもある `rustc` を起動して、終了コードと標準出力を受け取っています。

<!-- standalone -->
```rust
use std::process::Command;

fn main() {
    // 別のプロセスを起動し、終わるまで待って、出力をまとめて受け取る
    let out = Command::new("rustc").arg("--version").output().expect("rustc を起動できる");
    println!("success: {}", out.status.success()); // 終了コード 0 なら true
    println!("code: {:?}", out.status.code());
    let stdout = String::from_utf8_lossy(&out.stdout);
    println!("starts with rustc: {}", stdout.starts_with("rustc "));
    println!("stderr empty: {}", out.stderr.is_empty());
}
```

`output()` は、プロセスを起動して終わるまで待ち、終了の状態と標準出力・標準エラーをまとめて返します。配布コードの統合テストでは、これと同じ形で `Command::new(env!("CARGO_BIN_EXE_logsum"))` と書き、Cargo がビルドしたこの package の実行ファイルを起動しています。`CARGO_BIN_EXE_<名前>` は、統合テストをコンパイルするときにだけ Cargo が渡してくれる環境変数で、`env!` マクロがその値をコンパイル時にコードへ埋め込みます。

配布コードの `app::run` と `app::report` が、出力先を `&mut dyn Write` で受け取っているのも、上の例と同じ理由からです。実際、`output.rs` の単体テスト `json_without_top` は、`Vec<u8>` に書かせてから、その中身を文字列として比べています。

バイナリ crate を増やしたい場合もあります。`src/bin/` に置いたファイルは、それぞれが別のバイナリ crate になります。動作例の `examples/demo/src/bin/` にある三つのプログラムがその例で、`cargo run --bin semver` のように名前を選んで実行します。バイナリが複数あるときは、`Cargo.toml` の `default-run` で、`--bin` を省いたときにどれを実行するかを決めておきます。

## 6. 依存関係：版の範囲、`Cargo.lock`、feature

ここからは後半の、品質を保つ仕組みの話に入ります。最初は依存関係です。次の節で使う `clap` のように、外部のクレートを使いたいときは、`Cargo.toml` の `[dependencies]` に、クレートの名前と版の要求を書きます。ここでいう「版の要求」は、一つの版をぴったり指すものではなく、範囲を表すものです。この範囲と、実際に選ばれた版との関係を、まず図で見ておきます。

![Cargo.tomlに書くのは版の要求で、範囲を表す。cargoは範囲の中から版を選び、選んだ正確な版をCargo.lockに記録する。--lockedを付けると、Cargo.lockを書き換える必要があるときにエラーにし、記録した版だけでビルドする。](figures/version-resolution.png)

図4：`Cargo.toml` は範囲、`Cargo.lock` は選んだ一点。`--locked` は、その一点から外れるビルドを止める。

図4にあるように、`Cargo.toml` に書くのは範囲で、Cargo はその範囲の中から版を選び、選んだ一点を `Cargo.lock` に記録します。実際の `logsum` の `Cargo.toml` は、次のようになっています。

```toml
[package]
name = "logsum"
version = "0.8.0"
edition = "2024"
rust-version = "1.100"   # このクレートが必要とする最小の Rust の版

[dependencies]
anyhow = "=1.0.105"      # = は固定。講座の出力を版の更新で変えないため
clap = { version = "=4.6.10", features = ["derive"] }  # feature で derive マクロを有効にする
thiserror = "=2.0.21"
# 固定しない一般的な書き方なら clap = "4.6"（^4.6 と同じ：4.6.0 以上 5.0.0 未満）
```

`rust-version` については第11節で触れることにして、ここでは `[dependencies]` に注目します。版の要求は、セマンティックバージョニング（semver）の互換性の約束に基づいて解釈されます。何も記号を付けない書き方は `^` を付けたのと同じで、「互換性を壊さない範囲の更新なら受け入れる」という意味になります。記号ごとに許される範囲は、次の表のとおりです。

![依存関係：版の範囲、Cargo.lock、featureの表（列：要求・許す範囲・考え方）](figures/tables/table-05.png)

`^` の規則は、「左から見て最初の0でない桁が変わったら、互換性がない」と言い換えることができます。言葉だけではわかりにくいので、この規則を関数として書いてみます。

<!-- standalone -->
```rust
// ^ の要求 req に対して、版 v が互換かどうか（プレリリース版は扱わない簡略版）
fn caret_matches(req: (u64, u64, u64), v: (u64, u64, u64)) -> bool {
    if v < req {
        return false; // 要求より古い版は不可
    }
    match req {
        (0, 0, patch) => v == (0, 0, patch),  // 0.0.z：その版だけ
        (0, minor, _) => v.0 == 0 && v.1 == minor, // 0.y.z：minor が同じ
        (major, _, _) => v.0 == major,         // x.y.z：major が同じ
    }
}

fn main() {
    let req = (1, 2, 3);
    for v in [(1, 2, 3), (1, 9, 0), (2, 0, 0), (1, 2, 2)] {
        println!("^1.2.3 と {v:?}: {}", caret_matches(req, v));
    }
    println!("^0.4.0 と (0, 5, 0): {}", caret_matches((0, 4, 0), (0, 5, 0)));
}
```

`1.2.3` を要求したとき、`1.9.0` は互換ですが、`2.0.0` は互換ではありません。一方で `0.4.0` を要求したときは、最初の0でない桁が二つ目の数なので、`0.5.0` は互換ではないと判断されます。動作例の [semver](../examples/demo/src/bin/semver.rs) は、この規則を小さく写したもので、候補として並べた版のうちどれが要求を満たすかを表示します。

ただし、この講座の `logsum` では、`anyhow`・`thiserror`・`clap`（第9回からは `rayon`、第10回からは `tokio` も）をすべて `=` で固定しています。依存の版が更新されたことで、教材に載せた出力やエラーメッセージが変わってしまわないようにするためです。ライブラリとして他人に配るクレートでは事情が違い、利用者の側の版の選択を狭めすぎないように、`^` の範囲で書くのが普通です。

さて、要求が範囲である以上、そのままでは、実行するたびに範囲の中の違う版が選ばれるかもしれません。それを防ぐのが `Cargo.lock` で、実際に選んだ版を一つずつ記録したファイルです。さらに `--locked` を付けて実行すると、Cargo は `Cargo.lock` と違う版を選ぶ必要が出てきたときに、ファイルを勝手に書き換えずに失敗するようになります。アプリケーションでは `Cargo.lock` をリポジトリに含めておき、誰の手元でも同じ版で動くようにします。この講座のすべての package が `Cargo.lock` を持ち、すべてのコマンドに `--locked` を付けているのは、このためです。

版の話と並んで、依存関係にはもう一つ feature という仕組みがあります。feature は、クレートの機能の一部を、使う側が選んで有効にするための仕組みです。上の `Cargo.toml` で `clap` に `features = ["derive"]` と書いていたのがその例で、これによって derive マクロが使えるようになります。クレートの中では、feature が有効かどうかを `#[cfg(feature = "名前")]` で調べて、コンパイルする項目を切り替えられます。

<!-- standalone -->
```rust
// cfg は「この項目をコンパイルするかどうか」を決める。
// rustc に --cfg 'feature="verbose"' を渡すと、上の関数が選ばれる（Cargo は --features で渡す）
#[cfg(feature = "verbose")]
fn banner() -> &'static str {
    "詳細モード"
}

#[cfg(not(feature = "verbose"))]
fn banner() -> &'static str {
    "通常モード"
}

fn main() {
    println!("{}", banner());
    // cfg! は bool を返す。両方の分岐がコンパイルされ、値で選ぶ点が #[cfg] と違う
    if cfg!(debug_assertions) {
        println!("デバッグビルド");
    } else {
        println!("リリースビルド");
    }
}
```

`#[cfg(..)]` は、条件に合わない項目をそもそもコンパイルしないという指定です。この例では、`verbose` が有効かどうかによって、二つの `banner` のうち片方だけがコンパイルされます。動作例の `Cargo.toml` には `verbose = []` という feature を定義してあるので、`cargo run --bin features --features verbose` と実行すれば、切り替わる様子を確かめられます。

依存はたしかに便利ですが、一つ足すと、その依存先がさらに依存しているクレートも一緒に入ってきます。たとえば `clap` を一つ足しただけで、`Cargo.lock` には `clap_builder`・`clap_derive`・`anstream` など十数個のクレートが並びます。何がどこから入っているのかは、`cargo tree` で依存の木を表示して確かめられます。講座のCIは、ネットワークに頼らずに再現できるように、最初に [fetch-deps.py](../../../shared/scripts/fetch-deps.py) で `Cargo.lock` に記録された版を取得し、そのあと `--offline --locked` でビルドしています。依存を足すかどうかは、自分で書いた場合の量、依存先の保守の状況、ライセンス、ビルド時間などを比べて決めることになります。

## 7. テストは三つの入口から

依存の版を固定して、誰の手元でも同じものがビルドされるようになったら、次はそれが正しく動くことを確かめる仕組みです。Rustのテストは、置き場所によって三種類に分かれ、それぞれクレートを違う入口から確かめます。

![テストは異なる入口を確認する。公開関数のテスト：文字列入力と集計の契約。CLI統合テスト：終了コード・stdout・stderr。ドキュメントテスト：公開した使い方が動くか](figures/test-layers.png)

図5：三種類のテストは、それぞれ違う入口からクレートを確かめる。

図5の三つの入口を、置き場所や見える範囲も含めて表にすると次のようになります。

![テストは三つの入口からの表（列：種類・置き場所・見える範囲・確かめるもの）](figures/tables/table-06.png)

一つ目の単体テストは、テストしたい関数と同じファイルに、子モジュールとして置きます。子モジュールなので、第3節の規則によって、親の非公開の関数も呼べます。また、`#[cfg(test)]` が付いているので、`cargo build` のときには一切コンパイルされません。

<!-- standalone -->
```rust
fn normalize(level: &str) -> String {
    level.trim().to_ascii_uppercase()
}

fn main() {
    println!("{}", normalize(" info "));
}

// cargo test のときだけコンパイルされる。rustc --test でも同じ
#[cfg(test)]
mod tests {
    use super::*; // 親の非公開の関数も使える

    #[test]
    fn trims_and_uppercases() {
        assert_eq!(normalize(" warn\n"), "WARN");
    }

    #[test]
    #[should_panic] // パニックすることを期待するテスト
    fn index_out_of_range() {
        let v: Vec<u8> = Vec::new();
        let _ = v[0];
    }
}
```

`use super::*;` で親の名前をすべて取り込み、非公開の `normalize` を直接テストしています。二つ目のテストに付いている `#[should_panic]` は、パニックすることを期待するテストの印です。

二つ目の統合テストは、`tests/` ディレクトリに置き、クレートの外から公開APIだけを使って確かめます。配布コードの [requirements.rs](../solutions/reference/tests/requirements.rs) がこれに当たります。このファイルでは、第5節で見たように `env!("CARGO_BIN_EXE_logsum")` で実行ファイルのパスを得て、CLIを別のプロセスとして起動しています。終了コード、標準出力、標準エラーの三つをそろって確かめられるのは、この形のテストだけです。

三つ目のドキュメントテストは、`///` や `//!` で書いた文書の中のコードブロックです。`cargo test` は、それらを一つずつ別のプログラムとしてコンパイルし、実行します。文書に書いた例がいつの間にか古くなって動かなくなる、という問題を、これで防げます。配布コードの `lib.rs` の先頭に `//!` で書いた `parse_text` と `Summary` の例も、そのままテストとして実行されています。

Pythonでいえば pytest や doctest、Javaでいえば JUnit に当たる道具が、Rustでは最初から言語とCargoに入っているわけです。テストのために追加のパッケージを入れる必要はありません。

## 8. コマンドライン引数：手書きから clap へ

テストの入口がそろったところで、いよいよ `logsum` に引数を受け取らせます。第7回までの `logsum` は、引数を一切受け取りませんでした。今回は、読むファイル、不正な行の扱い、抽出の基準、出力形式の四つを、引数で選べるようにします。とはいえ、いきなり `clap` を使う前に、まず標準ライブラリだけで書いてみて、どこが手間になるのかを見ておきます。

<!-- standalone -->
```rust

#[derive(Debug, PartialEq)]
struct Options {
    json: bool,
    top: usize,
    paths: Vec<String>,
}

fn parse_args(args: &[&str]) -> Result<Options, String> {
    let mut options = Options { json: false, top: 3, paths: Vec::new() };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match *arg {
            "--json" => options.json = true,
            // 値を取るオプションは、次の要素を取り出して数値に直す。どちらの失敗も自分で文言を作る
            "--top" => {
                let value = iter.next().ok_or("--top には値が要る")?;
                options.top = value.parse().map_err(|_| format!("--top の値が数ではない: {value}"))?;
            }
            "-h" | "--help" => return Err("usage: logsum [--json] [--top N] PATH...".into()),
            flag if flag.starts_with('-') => return Err(format!("知らないオプション: {flag}")),
            path => options.paths.push(path.to_string()),
        }
    }
    if options.paths.is_empty() {
        return Err("PATH が要る".into());
    }
    Ok(options)
}

fn main() {
    println!("{:?}", parse_args(&["--json", "a.log", "b.log"]));
    println!("{:?}", parse_args(&["--top", "x", "a.log"]));
    println!("{:?}", parse_args(&["--verbose"]));
}
```

書いてみると、オプションが一つ増えるたびに、`match` の腕、エラーの文言、使い方の表示という三か所を直さなければならないことがわかります。さらに `--top=5` のような書き方を受け付けたり、`-h` の表示をきれいに整形したりするところまで手で書くと、本題の集計よりも長いコードになってしまいます。動作例の [args](../examples/demo/src/bin/args.rs) は、この形で `--json` と `--text` を受け付ける例です。

そこで `logsum` では、この部分を clap で宣言することにします。構造体に `#[derive(Parser)]` を付け、各フィールドに `#[arg(..)]` を書くと、引数の解析器、`--help` と `--version` の表示、誤りの報告までが自動で生成されます。

```rust
use std::path::PathBuf;
use clap::{Parser, ValueEnum};

/// `LEVEL|message` 形式のログを検証・抽出・集計する。
#[derive(Debug, Clone, Parser)]
#[command(name = "logsum", version)] // version は Cargo.toml の version を使う
pub struct Args {
    /// 読み込むログファイル。複数指定すると合算する。
    #[arg(required = true)]               // 位置引数。一つもなければ使い方の誤り
    pub paths: Vec<PathBuf>,

    /// 不正な行を読み飛ばして続ける。
    #[arg(long)]                          // bool のフィールドは値を取らないフラグになる
    pub skip: bool,

    /// 頻出メッセージを何件表示するか。
    #[arg(long, default_value_t = 3)]     // 文字列から usize への変換と、その失敗の報告も生成される
    pub top: usize,

    /// 出力形式。
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub format: Format,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Text, // --format text
    Json, // --format json
}
```

ドキュメントコメント `///` が、そのまま `--help` の説明文になります。省略した部分にある `--min-level` も同じ形で、`LevelArg` という列挙型を受け取るように宣言しています（完成例の [cli.rs](../solutions/reference/src/cli.rs)）。ここで `model::Level` に直接 `ValueEnum` を付けず、CLI用の型を別に用意して `From<LevelArg> for Level` で変換しているのには理由があります。ライブラリの中心にある型を、引数解析という外側の都合から切り離しておきたいからです。

これで `main.rs` は、次の数行だけになります。

```rust
use std::io::{self, Write};
use clap::Parser;
use logsum::{app, cli::Args};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();          // 誤りなら clap が使い方を表示し、終了コード2で終わる
    let mut out = io::stdout().lock();
    app::run(&args, &mut out)?;        // Err なら anyhow が文脈つきで表示し、終了コード1
    out.flush()?;
    Ok(())
}
```

`Args::parse()` は、解析に失敗するとその場でプロセスを終了させます。これはコマンドとしては便利ですが、テストで解析だけを確かめたいときには困ります。そういうときは `Args::try_parse_from(["logsum", "a.log", "--top", "1"])` を使うと、終了せずに `Result<Args, clap::Error>` が返ってきます。動作例の [clap_args](../examples/demo/src/bin/clap_args.rs) では、成功する場合、必須の引数が欠けている場合、列挙にない値を渡した場合の三つを試していて、実行すると次のように表示されます。

```text
paths=["app.log"] skip=true top=3
paths なし: MissingRequiredArgument
--min-level debug: InvalidValue
exit code: 2
```

こうした役割の道具は、他の言語にもあります。Pythonの `argparse`（`add_argument`）、Rubyの `OptionParser`、Javaの picocli（`@Option` 注釈）がそうです。参考までに、`argparse` で同じような宣言をした例を載せておきます。

<!-- compare -->
```python
import argparse

parser = argparse.ArgumentParser(prog="logsum")
parser.add_argument("paths", nargs="+")
parser.add_argument("--top", type=int, default=3)
parser.add_argument("--format", choices=["text", "json"], default="text")
args = parser.parse_args(["a.log", "--top", "1"])
print(args.paths, args.top, args.format)
```

clap とこれらとの違いは、宣言が型そのものになっていることです。`args.top` は最初から `usize` なので、数への変換に失敗するような入力は、そもそも `main` まで届きません。

引数の解析と切り離せないのが、終了コードの約束です。`logsum` では、成功したら0、入力や出力に失敗したら1、使い方を誤ったら2、と分けています。2は clap が決めて返し、1は、`main` が返した `Err` を受け取った標準ライブラリが決めます。`main` が `Result` を返すようにしておくと、`Err` のときに終了コード1で終わる仕組みになっているのです。シェルスクリプトやCIは、この数字を見て、どんな種類の失敗だったのかを判断します。

ここには、よくある誤解があります。それは、`#[derive(Parser)]` を付けた構造体はライブラリの外に置くべきだと思い込むことです。`logsum` では、むしろ `cli.rs` をライブラリの中に置き、`app::run(&Args, ..)` が `Args` を受け取るようにしています。こうしておくと、統合テストだけでなく、`Args::try_parse_from` で作った値を `app::report` に渡すような単体テストも書けるようになります。バイナリの側に残すのは、実際のコマンドラインを読む `Args::parse()` の一行だけです。この流れを図にすると次のようになります。

![コマンドラインの文字列は、clapのderiveで宣言したArgs構造体に解析される。解析に失敗すると使い方を表示して終了コード2で終わる。解析できた値はapp::runに渡り、集計の結果に応じて終了コードを返す。](figures/cli-layers.png)

図6：解析は `clap` に任せ、`app::run` は解析済みの値だけを受け取る。だからテストは引数の文字列を介さずに書ける。

図6のとおり、文字列の解析は `clap` に任せ、`app::run` は解析の済んだ値だけを受け取ります。だからこそ、テストを引数の文字列を介さずに書けるわけです。

## 9. ドキュメント

第7節で、文書の中のコード例がそのままテストになる、という話をしました。ここではその文書そのものの書き方を見ておきます。`///` で始まるコメントは、その直後にある項目のドキュメントになります。一方、`//!` で始まるコメントは、それを含んでいるモジュールやクレート自身のドキュメントになります。どちらもMarkdownで書き、`cargo doc --open` を実行すればHTMLとして読めます。

<!-- standalone -->
```rust
//! 単独で動く例。クレートの説明は //! で書く。

/// 重要度を表す文字列を正規化する。
///
/// 前後の空白を取り、大文字にする。空の入力は `None`。
///
/// # 例
///
/// ~~~
/// assert_eq!(normalize(" info "), Some("INFO".to_string()));
/// ~~~
pub fn normalize(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() { None } else { Some(trimmed.to_ascii_uppercase()) }
}

fn main() {
    println!("{:?} {:?}", normalize(" warn"), normalize("  "));
}
```

`normalize` の上に書いた `///` の部分が、この関数のドキュメントです。何をする関数かを一行で述べ、空行を挟んで詳しい説明を書き、`# 例` の見出しの下に使い方の例を載せています。この例が、第7節で見たドキュメントテストとして実行されます。

文書の中のコード例は、` ``` ` で囲んでも `~~~` で囲んでも構いません。Markdownには、この二種類のコードブロックの書き方があるからです。上の例で `~~~` を使っているのは、この本文自体がMarkdownで書かれていて、その中に入れ子にする必要があったからです。

文書と並んで、APIの正しい使い方をコンパイラに伝えるための属性もあります。その代表が `#[must_use]` で、これを付けた関数の戻り値を使わずに捨てると、警告が出ます。

<!-- standalone -->
```rust
/// 集計結果。捨てられると意味がないので must_use を付ける。
#[must_use = "集計結果を使わないなら、呼ぶ意味がない"]
fn count_errors(lines: &[&str]) -> usize {
    lines.iter().filter(|l| l.starts_with("ERROR")).count()
}

fn main() {
    // count_errors(&["ERROR|a"]); // この行は「unused return value」の警告になる
    let n = count_errors(&["ERROR|a", "INFO|b"]);
    println!("{n}");
}
```

コメントにしてある行を有効にすると、「unused return value」という警告が出ます。実は、第5回で見た「`Result` を捨てると警告になる」という性質も、`Result` 型そのものに `#[must_use]` が付いていることによるものです。

公開APIの文書に何を書くかについては、慣習があります。その関数が何をするのか、失敗したときに何を返すのか（`# Errors`）、パニックするのはどんなときか（`# Panics`）、そして使い方の例（`# Examples`）を書きます。

配布コードでは、文書を書き忘れないための仕組みも入れてあります。`Cargo.toml` の `[lints.rust]` に `missing_docs = "warn"` を設定しているので、公開した項目に文書がないと警告になり、Clippy を `-D warnings` で動かすCIでは失敗になります。統合テストのファイルの先頭にも `//!` の一行があるのは、テストのクレートもこの検査の対象になるからです。

## 10. 整形とLint

前の節の最後で、`[lints.rust]` と Clippy の名前が出てきました。この節では、その整形とLintの道具を順に見ていきます。

まず `cargo fmt` は、コードを標準の書式に整える道具です。書式をめぐる議論をなくし、変更の差分を読みやすくするためのものなので、設定はほとんど変えずにそのまま使います。CIでは `cargo fmt --check` を実行し、整形されていないコードがあれば失敗にします。

次の `cargo clippy` は、コンパイラよりも一歩踏み込んだ検査、つまりLintを行う道具です。誤りの疑いがある書き方、もっと簡潔に書ける書き方、遅くなる書き方などを指摘してくれます。この講座の教材を改稿したときにも、`unwrap_or_else(|_| 0)` は `unwrap_or(0)` と書ける、という指摘を受けて直した箇所がありました。

どのLintをどの水準で扱うかは、`Cargo.toml` の `[lints]` 表で、package ごとに決められます。

```toml
[lints.rust]
unsafe_code = "forbid"   # unsafe を書けない。この講座の全 package の設定
missing_docs = "warn"

[lints.clippy]
unwrap_used = "warn"     # 例：unwrap を使った箇所を警告する
```

`forbid` は違反をエラーにし、しかも個別の箇所で許可し直すこともできない、という最も強い水準です。`warn` は警告にとどめます。

とはいえ、Lintの指摘が当たらない場所もあります。個別の箇所でLintを抑えたいときは、`#[allow(..)]` よりも `#[expect(..)]` を使うのがよいでしょう。`expect` は「ここでは警告が出るはずだ」という宣言で、後でコードが変わって警告が出なくなると、今度は `expect` そのものが警告になります。そのおかげで、抑制だけが理由を失ったまま残り続ける、ということを防げます。

<!-- standalone -->
```rust
// 配布用の未完成コードなど、警告が出ると分かっている場所に理由を添えて付ける
#[expect(dead_code, reason = "第8回の演習で使う予定の関数")]
fn not_yet_used() {}

fn main() {
    println!("expect は、警告が消えたら自分が警告になる");
}
```

`reason` には、なぜ抑制するのかを書いておきます。

一方、この講座の `starter` では、あえて `#[allow(unused_variables)]` を使っています。学習者が実装を書き終えると、変数が使われるようになって抑制が要らなくなるからです。これを `expect` にしておくと、実装を終えた時点で警告が出て、抑制を外すように促されます。どちらを選ぶかは、その抑制を残しておいてよいかどうかで決めることになります。

## 11. 品質確認を手順にする

ここまでに、依存の固定、テスト、ドキュメント、整形、Lintという道具がそろいました。最後に、これらを誰が実行しても同じ結果になる手順としてまとめます。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
```

二行目の `--all-targets` は、ライブラリとバイナリだけでなく、テストや例もClippyの検査対象に含める指定です。`-D warnings` は、警告をすべて失敗として扱う指定です。

四つの手順と、それを誰が実行しても同じ結果にするために固定するものを、図にまとめておきます。

![品質確認は、cargo fmt --checkで書式、cargo clippyでLint、cargo testで振る舞い、cargo docでドキュメントを確かめる順に行う。誰が実行しても同じ結果になるように、依存の版はCargo.lockと--lockedで、Rustの版はCIで1.100.1に固定する。](figures/quality-steps.png)

図7：道具をそろえるだけでなく、実行の順序と版を固定して、誰が実行しても同じ結果にする。

ここでもう一つ固定しておくべきものがあります。Rust そのものの版です。Rust の版を固定していないと、新しい版で増えた Lint のせいで、昨日は通っていた CI が今日は失敗する、ということが起こりえます。この講座の CI は Rust 1.100.1 に固定したうえで、[ci.py](../../../shared/scripts/ci.py) で全回の package に上の手順を当てています。

第6節で後回しにした `rust-version` も、これに関係します。`rust-version` は、そのクレートが動くために必要な最小の Rust の版を宣言するものです。それより古い Rust でビルドしようとすると、Cargo がわかりやすいエラーを出してくれます。edition 2024 を使うだけなら Rust 1.85 以上で足りるのですが、講座のCIは 1.100.1 で検証しているので、`logsum` には `rust-version = "1.100"` と書いてあります。実際に検証していない古い版でも動く、と宣言してしまわないための値です。

## 12. 配布コードを読む

ここまでの節で扱ってきたことが、配布コードの中でどう使われているかを見ていきます。完成例は [solutions/reference/src/](../solutions/reference/src/lib.rs) にあります。今回新しく加わったのは `cli.rs`・`output.rs`・`app.rs` の三つで、それ以外は第7回までに作った module です。ファイルごとの役割と依存関係を表にまとめます。

![配布コードを読むの表（列：ファイル・役割・依存するもの・加わった回）](figures/tables/table-07.png)

この表で注目したいのは、依存の向きが一方向にそろっていることです。`line` と `model` は他のどの module も知らず、`parse`・`summary`・`query` はその上に乗っていて、`app` と `main` はいちばん端に置かれています。このおかげで、解析の規則を変えたいなら `parse.rs` だけを、表示の形式を変えたいなら `output.rs` だけを見ればよい、という構成になっています。`lib.rs` の先頭のドキュメントには、この依存の向きを図として書いてあります。

新しく加わった `app.rs` には四つの関数があり、受け持つ責任が段階的に大きくなるように並んでいます。そのうち最初の二つが次のコードです。

```rust
/// 複数の読み込み結果を一つにまとめる。parts の所有権を受け取り、中身を移動する
pub fn merge(parts: Vec<Parsed>) -> Parsed {
    let mut merged = Parsed::default();
    for mut part in parts {
        // append は part の要素を移動し、part 側を空にする。文字列の複製は起きない
        merged.records.append(&mut part.records);
        merged.rejected.append(&mut part.rejected);
    }
    merged
}

/// ファイルを順に読む。第9回でこの部分を並行版に差し替える
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    args.paths
        .iter()
        .map(|path| {
            load(path, args.policy())
                .with_context(|| format!("{} の集計に失敗しました", path.display()))
        })
        // Result の Iterator は Result<Vec<_>, _> に collect できる。最初の Err で止まる
        .collect()
}
```

`merge` は、ファイルごとの読み込み結果を受け取って一つにまとめます。`append` は要素を移動するので、文字列の複製は起きません。`load_all` は、ファイルを順に読み、第7回で見た `Result` の `collect` を使って、最初に失敗したファイルで止まるようにしています。

残りの二つのうち、`report` は読み込み済みの `Parsed` を受け取るだけで、ファイルには一切触れません。`run` は `merge(load_all(args)?)` の結果を `report` に渡すだけです。こうして読み込みと出力を分けておくと、第9回で `load_all` を並行版に差し替えても、`report` は変えずに済みます。

依存の向きを一方向に保つためには、trait を使って向きを逆にするという手もあります。たとえば集計の側が「入力から行をもらう」という trait を定義し、ファイルを読む側がそれを実装するようにすれば、集計の側はファイルの存在を知らずに済みます。

<!-- standalone -->
```rust
mod summary {
    // summary が「必要な操作」を定義する。入力の実装は知らない
    pub trait LineSource {
        fn lines(&self) -> Vec<String>;
    }

    pub fn count_errors(source: &dyn LineSource) -> usize {
        source.lines().iter().filter(|l| l.starts_with("ERROR")).count()
    }
}

mod input {
    use crate::summary::LineSource; // input が summary に依存する（逆向きにはならない）

    pub struct Fixed(pub Vec<&'static str>);

    impl LineSource for Fixed {
        fn lines(&self) -> Vec<String> {
            self.0.iter().map(|s| s.to_string()).collect()
        }
    }
}

fn main() {
    let source = input::Fixed(vec!["ERROR|a", "INFO|b", "ERROR|c"]);
    println!("{}", summary::count_errors(&source));
}
```

この例では、`summary` が `LineSource` という trait を定義し、`input` がそれを実装しています。`input` は `summary` に依存していますが、`summary` は `input` のことを何も知りません。実は、第6回の `SummarySink` は、出力の側でこれと同じことをしていました。また第10回では、入力の側に `Fetch` という trait を置き、ファイルの代わりに、わざと遅延を持たせた偽の入力を差し込むことになります。

配布コードを書くときに陥りやすい誤りも、二つ挙げておきます。`report` でよくある誤りは、`--min-level` で絞り込んだ後の記録を使って `Summary` まで作ってしまうことです。件数の集計は全件を対象にし、絞り込みの対象になるのは頻出メッセージの抽出だけです。テスト `top_and_min_level` は、`--min-level error` を指定しても `WARN=2` が表示されることを確かめて、この誤りを見つけます。

`main.rs` でよくある誤りは、`out.flush()` の結果を無視することです。標準出力がパイプにつながっていて、受け手のプログラムが先に終了していた場合などには、`flush` を呼んだ時点で初めて書き込みの失敗がわかることがあります。

実際に動かしてみるには、次のコマンドを使います。一行目はテキストでの集計、二行目はJSONでの出力、三行目は使い方の表示です。

```sh
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml -- shared/data/sample.log
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml -- shared/data/sample.log --format json
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml -- --help
```

一行目の出力は次のとおりです。

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
```

このほかに、動作例には本文の節に対応する実行プログラムが四つ用意してあります。どの節と対応しているかは、次の表のとおりです。

![配布コードを読むの表（列：プログラム・対応する節・内容）](figures/tables/table-08.png)

表で参照しているもの：[semver](../examples/demo/src/bin/semver.rs)、[features](../examples/demo/src/bin/features.rs)、[args](../examples/demo/src/bin/args.rs)、[clap_args](../examples/demo/src/bin/clap_args.rs)

## 13. テストは何を確かめているか

配布コードの中身を読んだので、それを確かめるテストのほうも見ておきます。統合テスト [requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、どれも第5節で見た `std::process::Command` でバイナリを起動し、`tests/fixtures/` に置いた入力に対する標準出力・標準エラー・終了コードを確かめています。関数の名前やシグネチャには依存していないので、内部の構成を変えても、同じテストのまま確かめられます。これに加えて、`output.rs` に単体テストが2件、`lib.rs` にドキュメントテストが1件あり、第3〜7回の回帰テスト（`tests/lesson03.rs`〜`lesson07.rs`）も同じ package の中で動きます。第7節で見た三つの入口が、すべてそろっていることになります。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-09.png)

表の中で、少し注意が必要なテストがあります。`starter` を配布した直後の状態では、`usage_error_exit_2` だけが成功します。引数の解析は `cli.rs` と `main.rs` に配布済みで、使い方を誤った場合は `app::run` を呼ぶ前に clap がプロセスを終了させるからです。この1件が成功しているのを見て、未実装の部分まで出来上がったと取り違えないように気をつけてください。

事後課題の後半の2件も、似た性質を持っています。この2件は、`app.rs` を書かなくても、`cli.rs` の宣言だけで成功します。それでもテストとして残してあるのは、宣言を変えたときに振る舞いが変わったことを知らせてくれる回帰テストとして役立つからです。たとえば `format` の型を `String` に変えてしまうと、`--format xml` が解析を通り抜けてしまい、`report` の中で別の形の失敗になります。終了コードが2から1に変わったことを、このテストが見つけてくれます。

## 14. 演習・事後課題・設計課題

テストの性質がわかったところで、演習に移ります。授業内の演習は、この回の最後の[演習問題](#演習問題)にまとめてあります。今回の対象は `src/app.rs` の `merge`・`load_all`・`report`・`run` の四つで、`cli.rs` と `output.rs` は配布済みです。`starter` を配布した直後の状態では、`cargo check` は成功し、`cargo test --test requirements` は1件成功・5件失敗・4件保留になります。失敗しているのは未実装の `todo!` があるためで、配布の時点で意図したとおりの状態です。前回までの回帰テストは、すべて成功します。最初は次のように、テストを一件ずつ動かしながら進めるとよいでしょう。

```sh
cd lectures/08-project-structure-and-quality/exercises/starter
cargo test --locked --test requirements text_report
```

演習に入る前に、診断例にも目を通しておきます。診断例は四つあり、どれも本文の中ですでに名前を挙げたものです。各ファイルの先頭のコメントに答えが書いてあるので、まずどのエラーになるかを予測して書き留め、それからファイルを開いて答え合わせをします。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-10.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[private_field.rs](../examples/diagnostics/private_field.rs)、[unresolved_import.rs](../examples/diagnostics/unresolved_import.rs)、[missing_path.rs](../examples/diagnostics/missing_path.rs)

予測を書いたら、次のコマンドで四つのファイルをまとめてコンパイルし、それぞれの最初のエラー行を表示して照らし合わせます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

授業の後に取り組む事後課題では、残りの統合テストを通したうえで、新たに `--format csv` を加えます。値の追加は `cli.rs` の `Format` で受け、`output.rs` に `write_csv` を足し、`app::report` で分岐させる、という三か所の変更になります。依存の向きをそろえておいたおかげで、変更がどこに及ぶかが前もって読めることを確かめてみてください。詳しくは [事後課題](../assignments/homework.md) にあります。

設計課題では、`logsum` を、他のプログラムから使うライブラリとして見直します。今の `lib.rs` は、第4節で見たとおり、すべての module を `pub mod` で公開しています。もしCLIを経由せずに「パスの一覧から `Summary` を得る」という入口を一つ作るとしたら、どの名前を公開し、どの module を `pub(crate)` に下げるかを決めてもらいます。手順は [設計課題の説明](#設計課題) にあります。

## 15. まとめと次回

最後に、今回の内容を振り返っておきます。要点は次の三つです。

- モジュールは `mod` で宣言して初めて存在する。項目は既定で非公開で、`pub`・`pub(crate)` と `pub use` で公開する名前を選ぶ。
- 判断の中身はライブラリに、外の世界との接続は `main` に置く。依存の向きを一方向にすると、変更の影響範囲が読める。
- 版の要求・`Cargo.lock`・`--locked`・Rust の版の固定で、誰の手元でも同じ結果を再現する。テストは単体・統合・ドキュメントの三つの入口から確かめる。

一方で、今回は扱わなかったものもあります。ワークスペースによる複数の package の管理、ビルドスクリプト（`build.rs`）、手続き的マクロの書き方（`#[derive(Parser)]` については使う側だけを扱いました）、そして crates.io への公開は、発展編で扱う内容です。

次回は並行処理を扱います。今回の `load_all` は、複数のファイルを一つずつ順に読んでいました。これを同時に読むようにするとき、`Args` や読み込み結果をどうやってスレッドへ渡し、結果をどう集めるのかを考えます。第12節で見たとおり、`report` と `output` には手を入れず、`load_all` の中身だけを差し替えることになります。

## 一次資料

- [The Rust Programming Language 7. Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)：package・crate・module、公開範囲、`use`。
- [The Rust Programming Language 11. Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)：単体テストと統合テスト。
- [The Cargo Book: Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)：版の要求の書き方。
- [The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html)：feature の定義と有効化。
- [The Cargo Book: The Manifest Format（lints、rust-version）](https://doc.rust-lang.org/cargo/reference/manifest.html)：`[lints]` 表と `rust-version`。
- [The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)：ドキュメントテスト。
- [Clippy の Lint 一覧](https://rust-lang.github.io/rust-clippy/master/index.html)：Clippy が指摘する項目。
- [clap 4.6.10 derive tutorial](https://docs.rs/clap/4.6.10/clap/_derive/_tutorial/index.html)：`#[derive(Parser)]` と `#[arg]` 属性の一覧。
- [The Cargo Book: Environment variables（CARGO_BIN_EXE_<name>）](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates)：統合テストからバイナリを起動するための変数。

## 演習問題

`logsum` を、ライブラリと薄いバイナリに分けた構成にする。引数は `clap` の derive で宣言済み。`app` module で、複数ファイルの読み込み・合算・集計・抽出・出力をつなぐ。

### 実装の契約

`src` の他のmoduleは第7回の完成例と同じで、今回新しく加わる `cli.rs`（引数の宣言）と `output.rs`（テキストとJSONの出力）も配布済み。自分の第7回の解答を使ってもよい。対象は `src/app.rs` の四つの関数。

#### merge

`Vec<Parsed>` の所有権を受け取り、`records` と `rejected` を `append` で一つの `Parsed` へ移す。文字列を複製しない。ファイルの順序を保つ。

#### load_all

`args.paths` を順に `parse::load(path, args.policy())` で読む。失敗には `with_context` でパスを含む文脈を付け、`Result<Vec<_>, _>` へ `collect` して最初の失敗で止める。

#### report

`Summary::from_parsed` で全件を集計し、頻出メッセージだけを `at_least(.., args.min_level.into())` で絞ってから `top_messages(.., args.top)` で選ぶ。`args.format` で `write_text` か `write_json` を呼び分ける。ファイルには触れない。

#### run

`merge(load_all(args)?)` の結果を `report` へ渡すだけにする。途中で標準出力へ直接書かない。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は1件成功・5件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` を、CLIを経由せずに他のプログラムから使うライブラリとして見直す。今の `lib.rs` はすべての module を `pub mod` で公開し、よく使う型だけを `pub use` で根に再公開している。

要求は次のとおり。関数名・引数・戻り値の型は自分で決める。

- パスの一覧と不正な行の扱いを受け取り、合算した集計結果を返す入口を、crate の根に一つ作る。失敗はパスを含む型付きのエラーで返し、`anyhow` を公開APIに出さない。
- その入口のドキュメントに、使い方の例をドキュメントテストとして書く。
- `pub mod` のうち、どれを `pub(crate)` か非公開に下げられるかを一覧にする。下げた場合に `tests/lessonNN.rs` のどれが外から使えなくなるかも書く（実際に下げなくてよい）。
- 入口の振る舞いを、`tests/` に統合テストとして二つ以上書く。成功と、存在しないファイルの失敗を含める。

比べる観点は、利用者が覚える名前の数、内部の module を分け直したときに利用者のコードが変わるかどうか、CLIとライブラリでエラーの型をそろえるかどうか。

評価の観点：入口のシグネチャが所有権と失敗の型を説明できているか（40%）、ドキュメントテストと統合テストが成功と失敗の両方を確かめているか（30%）、公開範囲の一覧が理由つきで書かれているか（30%）。

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

# 第8回 講義テキスト：アプリケーション構成と品質保証

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

第7回までのコードは、一つの `lib.rs` に型と関数を並べていました。小さいうちはそれで困りませんが、解析・集計・入出力・CLIが同じファイルに混ざると、どこを変えるとどこに影響するかが見えにくくなります。今回の問いは「変更と検証を続けられるプロジェクトにするにはどうするか」です。

前半はコードの置き場所の話です。Rustでは、モジュールで名前の範囲を区切り、`pub` で外から見える名前を選びます。既定ではすべて非公開で、公開するものだけに印を付けます。Pythonのアンダースコアの慣習や、Javaの `public`/`private` と比べると、公開の範囲をより細かく、しかもコンパイラが守る形で決められます。

後半は品質を保つ仕組みの話です。依存関係の版の決め方、三種類のテスト、ドキュメント、整形とLint、そしてそれらを誰の手元でも同じ結果で再現する方法を扱います。Rustでは、これらの多くがCargoという一つの道具にまとまっています。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 第7回の確認：集計処理のレビュー |
| 15〜40分 | package・crate・module、公開範囲、`use` と再公開、依存関係 |
| 40〜65分 | 単体テスト・統合テスト・ドキュメントテスト、整形、Clippy |
| 65〜105分 | 演習：プロジェクトの再構成と統合テスト |
| 105〜120分 | 品質確認の手順と、最終課題の要件 |

この回を終えると、次のことができるようになります。

- package・crate・module の違いを説明し、ファイルとモジュールの対応を読める。
- `pub`・`pub(crate)` と再公開で、公開APIと内部実装を分けられる。
- 依存の版の書き方、`Cargo.lock`、feature の役割を説明できる。
- 単体テスト・統合テスト・ドキュメントテストを、確かめたい入口に応じて使い分けられる。
- 整形・Lint・テストを、手順として再現できる形にまとめられる。

## 1. package・crate・module

三つの言葉は、大きいほうから次のように入れ子になっています。

| 単位 | 何か | 今回の例 |
| --- | --- | --- |
| package | `Cargo.toml` 一つで管理される単位。crate を一つ以上含む | `lecture08-reference` |
| crate | コンパイルの単位。ライブラリ crate は一つまで、バイナリ crate は複数 | `src/lib.rs`（ライブラリ）、`src/main.rs`（バイナリ） |
| module | crate の中の名前の区切り。木の形に入れ子になる | `parser`、`engine`、`input`、`output`、`model` |

Pythonでは、ファイルが自動的にモジュールになり、ディレクトリと `__init__.py` がパッケージになります。Javaでは、ディレクトリの構造とパッケージ名を一致させ、配布単位は JAR です。Rustでは、ファイルを置いただけではモジュールになりません。親のモジュールに `mod parser;` と書いて、初めて `parser.rs` がモジュールの木に加わります。

この「宣言しないと存在しない」という規則は、最初は手間に見えます。その代わり、`lib.rs` の `mod` 宣言を読めばクレートの構成が分かり、使われていないファイルが紛れ込むこともありません。

## 2. モジュールの木とファイル

モジュールは、ファイルに分けても、一つのファイルの中に書いても同じ意味になります。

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

ファイルに分けるときの対応は次のとおりです。

| 宣言を書く場所 | 宣言 | 中身を探すファイル |
| --- | --- | --- |
| `src/lib.rs` | `mod parser;` | `src/parser.rs` |
| `src/lib.rs` | `mod engine;` | `src/engine.rs`（または `src/engine/mod.rs`） |
| `src/engine.rs` | `mod rules;` | `src/engine/rules.rs` |

配布コードは、五つのモジュールをすべて `src/` 直下のファイルに置いています。

![入力から出力まで、責任の境界を読む。main / input：引数・読取・終了コード。parser / engine：妥当性検証と集計を分ける。output / Write：結果を出し、失敗も返す](figures/module-boundaries.png)

図1：配布コードのモジュールと、それぞれの責任。

パスの書き方は三つあります。`crate::` はクレートの根から、`super::` は親のモジュールから、`self::` は今のモジュールからたどります。名前だけで呼べるのは、同じモジュールの中の名前と、`use` で取り込んだ名前だけです。兄弟のモジュールの関数を名前だけで呼ぶと E0425 になります（[missing_path.rs](../examples/diagnostics/missing_path.rs)）。

## 3. 公開範囲：既定は非公開

Rustでは、関数・型・モジュール・フィールドのすべてが、既定で非公開です。非公開の項目は、それを定義したモジュールと、その子孫のモジュールからだけ見えます。

| 書き方 | 見える範囲 |
| --- | --- |
| （何も書かない） | 同じモジュールとその子孫 |
| `pub(super)` | 親のモジュールまで |
| `pub(crate)` | 同じクレートの中すべて |
| `pub` | どこからでも（親のモジュールが公開されていれば、クレートの外からも） |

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

`pub(super)` は、入れ子のモジュールで「親には見せるが、それより外には見せない」ときに使います。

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

非公開の関数を外から呼ぶと E0603（[rejected.rs](../examples/diagnostics/rejected.rs)）、非公開のフィールドを外から読むと E0616 になります（[private_field.rs](../examples/diagnostics/private_field.rs)）。

構造体を `pub` にしても、フィールドは非公開のままです。非公開のフィールドが一つでもあると、外からはその構造体を `Summary { .. }` と直接作れなくなります。第4回のスマートコンストラクタは、この性質を使っていました。

Pythonでは、名前の先頭にアンダースコアを付けて「内部用」と示しますが、あくまで慣習です。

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

Rubyの `private` はメソッドの呼び出し方を制限しますが、`send` を使えば外から呼べます。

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

Javaの `private` は言語が守りますが、既定（何も書かない）はパッケージ内に公開される package-private です。Rustの既定は「モジュールの中だけ」なので、Javaより一段狭い範囲から始まります。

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

## 4. `use` と再公開

`use` は、長いパスに短い名前を付けて、今のモジュールに取り込みます。`pub use` は、取り込んだ名前をさらに外へ公開し直します（再公開）。

![内部の構成と、公開する名前を分ける。内部module：parser / engine / input / output。lib.rsの公開入口：summarize_text / run_path。外部の利用者：内部ファイルへ直接依存しない](figures/public-api.png)

図2：内部のモジュールは非公開のまま、`lib.rs` で必要な名前だけを公開する。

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

配布コードの `lib.rs` は、`mod engine;` で非公開のモジュールを読み込み、`pub use engine::Summary;` で型だけを公開しています。利用者は `lecture08_reference::Summary` と書き、`engine` というモジュールの存在を知りません。そのため、後で `engine` を `stats` に改名しても、利用者のコードは変わりません。

`use` のパスが存在しない名前を指していると E0432 になります（[unresolved_import.rs](../examples/diagnostics/unresolved_import.rs)）。ファイルを作ったのに `mod` 宣言を書き忘れた場合も、同じエラーになります。

`use` の書き方にはいくつかの慣習があります。関数は親のモジュールまで取り込んで `parser::parse_text(..)` と呼び、型は型そのものを取り込んで `Record` と書くことが多いです。関数の出どころが呼び出し側で分かり、型の名前は短く保てるからです。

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

## 5. ライブラリとCLIを分ける

一つのpackageに `src/lib.rs` と `src/main.rs` の両方を置くと、ライブラリcrateとバイナリcrateが一つずつできます。バイナリ側からは、ライブラリを外部のクレートと同じように `lecture08_reference::run_path` と呼びます。

この分け方の利点は、判断の中身をすべてライブラリに置けることです。`main` に残るのは、引数を読む、標準出力を確保する、結果を終了コードに変える、という外の世界との接続だけになります。ライブラリの関数は引数と戻り値で確かめられるので、テストが書きやすくなります。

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

統合テストから実行ファイルを起動する部分は、標準ライブラリの `std::process::Command` で書きます。次の例は、自分自身ではなく、どの環境にもある `rustc` を起動して、終了コードと標準出力を受け取ります。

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

配布コードの統合テストでは、`Command::new(env!("CARGO_BIN_EXE_lecture08-reference"))` として、Cargo がビルドしたこのpackageの実行ファイルを起動しています。

配布コードの `run_path` が出力先を `&mut dyn io::Write` で受け取っているのも、同じ理由です。テストの `writer_failure` は、書き込みに必ず失敗する `Write` を渡して、失敗が `AppError::Io` として返ることを確かめています。

`src/bin/` に置いたファイルは、それぞれ別のバイナリcrateになります。動作例の `examples/demo/src/bin/` にある三つのプログラムがその例で、`cargo run --bin semver` のように名前で選んで実行します。複数のバイナリがあるときは、`Cargo.toml` の `default-run` で `--bin` を省いたときの既定を決めます。

## 6. 依存関係：版の範囲、`Cargo.lock`、feature

外部のクレートは、`Cargo.toml` の `[dependencies]` に名前と版の要求を書いて使います。

```toml
[package]
name = "log-summary"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"    # このクレートが必要とする最小の Rust の版

[dependencies]
clap = "4.5"             # ^4.5 と同じ：4.5.0 以上 5.0.0 未満
serde = { version = "1", features = ["derive"] }
```

版の要求は、セマンティックバージョニング（semver）の互換性の約束に基づいて解釈されます。何も付けない書き方は `^` と同じで、「互換性を壊さない範囲の更新は受け入れる」という意味です。

| 要求 | 許す範囲 | 考え方 |
| --- | --- | --- |
| `1.2.3`（`^1.2.3`） | `>=1.2.3, <2.0.0` | major が同じなら互換 |
| `0.4.0`（`^0.4.0`） | `>=0.4.0, <0.5.0` | 0.x では minor の変更を互換性の破壊とみなす |
| `~1.2.3` | `>=1.2.3, <1.3.0` | patch の更新だけ |
| `=1.2.3` | `1.2.3` のみ | 固定する |

`^` の規則は、「左から見て最初の0でない桁が変わったら互換性がない」と言い換えられます。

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

動作例の [semver](../examples/demo/src/bin/semver.rs) は、この規則を小さく写したもので、候補の版のどれが要求を満たすかを表示します。この講座のCIでは、非同期ランタイムを `tokio = "=1.54.1"` と固定しています。教材の出力が版の更新で変わらないようにするためです。

要求は範囲なので、そのままでは実行するたびに違う版が選ばれるかもしれません。`Cargo.lock` は、実際に選んだ版を一つずつ記録したファイルです。`--locked` を付けて実行すると、Cargo は `Cargo.lock` と違う版を選ぶ必要が出たときに、勝手に書き換えずに失敗します。アプリケーションでは `Cargo.lock` をリポジトリに含めて、誰の手元でも同じ版で動くようにします。この講座の全package が `Cargo.lock` を持ち、全コマンドに `--locked` を付けているのはこのためです。

feature は、クレートの機能の一部を、使う側が選んで有効にする仕組みです。有効にしたかどうかは `#[cfg(feature = "名前")]` で分岐できます。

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

動作例の `Cargo.toml` には `verbose = []` という feature を定義してあり、`cargo run --bin features --features verbose` で切り替えを確かめられます。

依存は便利ですが、一つ足すとその依存先の依存も一緒に入ってきます。`cargo tree` で依存の木を表示し、何がどこから入っているかを確かめられます。依存を足すかどうかは、手で書く量、保守の状況、ライセンス、ビルド時間を比べて決めます。

## 7. テストは三つの入口から

Rustのテストは、置き場所によって三種類あります。

![テストは異なる入口を確認する。公開関数のテスト：文字列入力と集計の契約。CLI統合テスト：終了コード・stdout・stderr。ドキュメントテスト：公開した使い方が動くか](figures/test-layers.png)

図3：三種類のテストは、それぞれ違う入口からクレートを確かめる。

| 種類 | 置き場所 | 見える範囲 | 確かめるもの |
| --- | --- | --- | --- |
| 単体テスト | 同じファイルの `#[cfg(test)] mod tests` | 非公開の項目も | 内部の関数の細かい振る舞い |
| 統合テスト | `tests/*.rs`（一ファイルが一クレート） | 公開APIと実行ファイル | 利用者から見た契約 |
| ドキュメントテスト | `///` の中のコードブロック | 公開API | 文書に書いた使い方が動くこと |

単体テストは、テスト対象と同じファイルに子モジュールとして置きます。子モジュールなので、親の非公開の関数も呼べます。`#[cfg(test)]` が付いているので、`cargo build` では何もコンパイルされません。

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

統合テストは `tests/` に置き、クレートの外から公開APIだけを使います。配布コードの [requirements.rs](../solutions/reference/tests/requirements.rs) がそれで、さらに `env!("CARGO_BIN_EXE_lecture08-reference")` で実行ファイルのパスを得て、CLIを別のプロセスとして起動しています。終了コード、標準出力、標準エラーの三つを確かめられるのは、この形だけです。

ドキュメントテストは、`///` や `//!` の中に書いたコードブロックです。`cargo test` が一つずつ別のプログラムとしてコンパイルして実行します。文書の例が古くなって動かなくなる、という問題を防げます。配布コードの `summarize_text` の文書にある例は、そのままテストとして実行されます。

Pythonの pytest や doctest、Javaの JUnit に相当する道具が、Rustでは言語とCargoに最初から入っています。テストのための追加のパッケージは要りません。

## 8. コマンドライン引数

配布コードのCLIは、引数がちょうど一つであることだけを確かめる単純なものです。オプションが増えると、手で書く解析は長くなります。

<!-- standalone -->
```rust
#[derive(Debug, PartialEq)]
struct Options {
    json: bool,
    path: String,
}

fn parse_args(args: &[&str]) -> Result<Options, String> {
    let mut json = false;
    let mut path = None;
    for arg in args {
        match *arg {
            "--json" => json = true,
            "-h" | "--help" => return Err("usage: log-summary [--json] PATH".into()),
            flag if flag.starts_with('-') => return Err(format!("知らないオプション: {flag}")),
            value if path.is_none() => path = Some(value.to_string()),
            extra => return Err(format!("余分な引数: {extra}")),
        }
    }
    let path = path.ok_or("PATH が要る")?;
    Ok(Options { json, path })
}

fn main() {
    println!("{:?}", parse_args(&["--json", "sample.log"]));
    println!("{:?}", parse_args(&["sample.log", "extra"]));
    println!("{:?}", parse_args(&["--verbose"]));
}
```

実務では、この部分を clap というクレートで書くことが多いでしょう。構造体に `#[derive(clap::Parser)]` を付け、フィールドに属性を書くと、解析・`--help` の表示・誤りの報告が生成されます。Pythonの `argparse` やJavaの picocli に相当します。この講座の演習では外部クレートを使わないので、名前と役割の紹介にとどめます。動作例の [args](../examples/demo/src/bin/args.rs) は、手で書いた解析で `--json` と `--text` を受け付ける例です。

終了コードは、成功が0、入力や出力の失敗が1、使い方の誤りが2、と分けています。シェルスクリプトやCIは、この数字で失敗の種類を判断します。

## 9. ドキュメント

`///` で始まるコメントは、直後の項目のドキュメントになります。`//!` は、それを含むモジュールやクレート自身のドキュメントです。どちらもMarkdownで書き、`cargo doc --open` でHTMLとして読めます。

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

文書の中のコード例は、` ``` ` でも `~~~` でも囲めます（Markdownの二種類のコードブロック）。上の例は、本文のMarkdownの中に入れ子にするために `~~~` を使っています。

文書と並んで、APIの使い方をコンパイラに伝える属性もあります。`#[must_use]` を付けた関数の戻り値を捨てると、警告が出ます。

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

`Result` 型そのものに `#[must_use]` が付いているので、失敗しうる関数の戻り値を捨てると警告が出ます。第5回で見た性質は、この属性によるものです。

公開APIの文書には、何をするか、失敗するとき何を返すか（`# Errors`）、パニックするのはどんなときか（`# Panics`）、使い方の例（`# Examples`）を書くのが慣習です。

配布コードの `Cargo.toml` には `[lints.rust]` に `missing_docs = "warn"` を設定してあります。公開した項目に文書がないと警告になり、Clippy を `-D warnings` で動かすCIでは失敗します。統合テストのファイルの先頭に `//!` の一行があるのは、テストのクレートもこの対象になるからです。

## 10. 整形とLint

`cargo fmt` はコードを標準の書式に整えます。書式の議論をなくし、差分を読みやすくするための道具なので、設定はほとんど変えずに使います。CIでは `cargo fmt --check` で、整形されていないコードを失敗にします。

`cargo clippy` は、コンパイラより踏み込んだ検査（Lint）を行います。誤りの疑いがある書き方、もっと簡潔に書ける書き方、遅い書き方を指摘します。この講座の改稿でも、`unwrap_or_else(|_| 0)` を `unwrap_or(0)` にせよ、という指摘を受けて直した箇所があります。

Lintの水準は、`Cargo.toml` の `[lints]` 表でpackageごとに決められます。

```toml
[lints.rust]
unsafe_code = "forbid"   # unsafe を書けない。この講座の全 package の設定
missing_docs = "warn"

[lints.clippy]
unwrap_used = "warn"     # 例：unwrap を使った箇所を警告する
```

個別の箇所でLintを抑えるときは、`#[allow(..)]` より `#[expect(..)]` を使います。`expect` は「ここで警告が出るはずだ」という宣言で、後でコードが変わって警告が出なくなると、今度は `expect` 自体が警告になります。抑制が理由を失ったまま残るのを防げます。

<!-- standalone -->
```rust
// 配布用の未完成コードなど、警告が出ると分かっている場所に理由を添えて付ける
#[expect(dead_code, reason = "第8回の演習で使う予定の関数")]
fn not_yet_used() {}

fn main() {
    println!("expect は、警告が消えたら自分が警告になる");
}
```

この講座の `starter` が `#[allow(unused_variables)]` を使っているのは、学習者が実装した後に抑制が要らなくなるからです。`expect` にすると、実装した時点で警告が出て、抑制を外すよう促されます。どちらを選ぶかは、抑制を残してよいかどうかで決めます。

## 11. 品質確認を手順にする

ここまでの道具を、誰が実行しても同じ結果になる手順にまとめます。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
```

`--all-targets` は、ライブラリとバイナリだけでなく、テストや例もClippyの対象にします。`-D warnings` は警告を失敗として扱います。Rust の版も固定しないと、新しい版で増えた Lint によって、昨日通った CI が今日失敗することがあります。この講座の CI は Rust 1.100.1 に固定し、[ci.py](../../../shared/scripts/ci.py) で全回の package に上の手順を当てています。

`rust-version` は、そのクレートが動く最小の Rust の版を宣言するものです。それより古い Rust でビルドしようとすると、Cargo が分かりやすいエラーを出します。edition 2024 は Rust 1.85 以上が必要なので、配布コードには `rust-version = "1.85"` を書いてあります。

## 12. 配布コードを読む

完成例は [solutions/reference/src/](../solutions/reference/src/lib.rs) にあります。

| ファイル | 公開範囲 | 役割 | 依存するもの |
| --- | --- | --- | --- |
| `lib.rs` | 公開入口 | 再公開、`AppError`、`summarize_text`、`run_path` | 全モジュール |
| `model.rs` | 型を `pub use` で公開 | `Level`、`Record` | なし |
| `parser.rs` | `ParseError` だけ公開 | テキストを `Record` の列に | `model` |
| `engine.rs` | `Summary` だけ公開 | 件数を数える | `model` |
| `input.rs` | 非公開（`pub(crate)`） | ファイルを読む | 標準ライブラリ |
| `output.rs` | 非公開（`pub(crate)`） | 結果を書く | `engine` の `Summary` |
| `main.rs` | バイナリ | 引数と終了コード | ライブラリの公開API |

依存の向きが一方向になっていることに注目します。`model` はどこにも依存せず、`parser` と `engine` は `model` だけに依存し、入出力は端に置かれています。解析の規則を変えるなら `parser.rs` だけ、表示形式を変えるなら `output.rs` だけを見ればよい、という構成です。

依存の向きを保つために、trait を使って向きを逆にすることもできます。集計の側が「入力から行をもらう」という trait を定義し、ファイルを読む側がそれを実装すれば、集計はファイルの存在を知らずに済みます。

<!-- standalone -->
```rust
mod engine {
    // engine が「必要な操作」を定義する。入力の実装は知らない
    pub trait LineSource {
        fn lines(&self) -> Vec<String>;
    }

    pub fn count_errors(source: &dyn LineSource) -> usize {
        source.lines().iter().filter(|l| l.starts_with("ERROR")).count()
    }
}

mod input {
    use crate::engine::LineSource; // input が engine に依存する（逆向きにはならない）

    pub struct Fixed(pub Vec<&'static str>);

    impl LineSource for Fixed {
        fn lines(&self) -> Vec<String> {
            self.0.iter().map(|s| s.to_string()).collect()
        }
    }
}

fn main() {
    let source = input::Fixed(vec!["ERROR|a", "INFO|b", "ERROR|c"]);
    println!("{}", engine::count_errors(&source));
}
```

第6回の `SummarySink` は、出力の側でこれと同じことをしていました。配布コードの `input.rs` は小さいので trait にしていませんが、テストでファイルを使わずに入力を差し替えたくなったら、この形に変えます。

`run_path` でよくある誤りは、`summarize_text` を使わずに `parser` と `engine` を直接呼ぶことです。動きは同じですが、公開入口が二つの経路を持つことになり、片方だけ直す誤りが起きやすくなります。

`main.rs` でよくある誤りは、`out.flush()` の結果を無視することです。標準出力がパイプで、受け手が先に終了していると、`flush` で初めて書き込みの失敗が分かることがあります。

```sh
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml -- shared/data/sample.log
cargo run --locked --manifest-path lectures/08-project-structure-and-quality/examples/demo/Cargo.toml --bin semver
```

動作例には、本文の節に対応する実行プログラムが三つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [semver](../examples/demo/src/bin/semver.rs) | 6 | `^`・`~`・`=` が許す版の範囲 |
| [features](../examples/demo/src/bin/features.rs) | 6 | `#[cfg(feature)]`、`cfg!`、`CARGO_PKG_*` |
| [args](../examples/demo/src/bin/args.rs) | 8 | 手書きの引数解析と終了コード |

## 13. テストは何を確かめているか

統合テスト [requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。加えて、`parser.rs` に単体テストが2件、`lib.rs` にドキュメントテストが2件あります。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `text_summary` | 公開関数で集計できる | 集計を呼ばない | 授業内 |
| `empty_text` | 空のテキストは全部0 | 空を失敗にする | 授業内 |
| `parse_failure` | 不正な行の番号が返る | 解析の失敗を捨てる | 授業内 |
| `cli_success` | 終了コード0、標準出力に一行、標準エラーは空 | 結果を標準エラーに書く | 授業内 |
| `cli_bad_input` | 終了コード1、標準出力は空、標準エラーに行番号 | 部分的な結果を出力する | 授業内 |
| `cli_usage` | 引数なしで終了コード2 | 使い方の誤りを1にする | 授業内 |
| `missing_file` | ファイルなしで終了コード1 | パニックする（終了コード101） | 事後課題 |
| `too_many_args` | 引数二つで終了コード2 | 余分な引数を無視する | 事後課題 |
| `writer_failure` | 書き込みの失敗が `AppError::Io` | 書き込みの結果を捨てる | 事後課題 |
| `empty_file` | 空のファイルで全部0を出力 | 空のファイルを失敗にする | 事後課題 |

`starter` の初期状態では `cli_usage` だけが成功します。引数の数の検査は `main.rs` に配布済みで、`run_path` を呼ぶ前に終わるからです。この1件の成功を、未実装の部分の完成と取り違えないように注意します。

## 14. 演習・事後課題・設計課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。`starter` の初期状態では、`cargo check` は成功し、`cargo test` の統合テストは1件成功・5件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。

```sh
cd lectures/08-project-structure-and-quality/exercises/starter
cargo test --locked --test requirements cli_success
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../examples/diagnostics/rejected.rs) | 非公開の関数はモジュールの外から呼べない |
| [private_field.rs](../examples/diagnostics/private_field.rs) | 構造体が公開でもフィールドは非公開 |
| [unresolved_import.rs](../examples/diagnostics/unresolved_import.rs) | `use` のパスが存在しない |
| [missing_path.rs](../examples/diagnostics/missing_path.rs) | 兄弟モジュールの関数は名前だけでは呼べない |

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、残りの統合テストを通すことと、READMEに実行方法・入力形式・失敗時の動作を書くことです。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、出力形式に JSON を加えます。`--json` オプションを受け付け、`{"info":1,"warn":1,"error":1}` を出力する機能を、どのモジュールに置くか、公開APIをどう変えるか（`run_path` に引数を足すか、新しい関数を作るか）を決めてください。手順は [設計課題の説明](../exercises/README.md#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- モジュールは `mod` で宣言して初めて存在する。項目は既定で非公開で、`pub`・`pub(crate)` と `pub use` で公開する名前を選ぶ。
- 判断の中身はライブラリに、外の世界との接続は `main` に置く。依存の向きを一方向にすると、変更の影響範囲が読める。
- 版の要求・`Cargo.lock`・`--locked`・Rust の版の固定で、誰の手元でも同じ結果を再現する。テストは単体・統合・ドキュメントの三つの入口から確かめる。

今回扱わなかったものもあります。ワークスペースによる複数packageの管理、ビルドスクリプト（`build.rs`）、手続き的マクロ、crates.io への公開は、発展編の内容です。

次回は並行処理です。今回の `run_path` は一つのファイルを読みました。複数のファイルを同時に読むとき、データをどうスレッドへ渡し、結果をどう集めるかを考えます。

## 一次資料

- [The Rust Programming Language 7. Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)：package・crate・module、公開範囲、`use`。
- [The Rust Programming Language 11. Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)：単体テストと統合テスト。
- [The Cargo Book: Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)：版の要求の書き方。
- [The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html)：feature の定義と有効化。
- [The Cargo Book: The Manifest Format（lints、rust-version）](https://doc.rust-lang.org/cargo/reference/manifest.html)：`[lints]` 表と `rust-version`。
- [The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)：ドキュメントテスト。
- [Clippy の Lint 一覧](https://rust-lang.github.io/rust-clippy/master/index.html)：Clippy が指摘する項目。
- [clap](https://docs.rs/clap)：第8節で紹介した引数解析のクレート。

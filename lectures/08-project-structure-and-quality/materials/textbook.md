# 第8回 講義テキスト：アプリケーション構成と品質保証

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

第3回から育ててきた `logsum` は、第7回の時点で行の分解・型・解析・集計・出力先・抽出の六つの module を持っています。ただし、まだ固定の入力を集計して表示するだけで、利用者が引数でファイルや出力形式を選ぶことはできません。機能を足すたびに `main.rs` が膨らむと、どこを変えるとどこに影響するかが見えにくくなります。今回の問いは「変更と検証を続けられるプロジェクトにするにはどうするか」です。

前半はコードの置き場所の話です。Rustでは、モジュールで名前の範囲を区切り、`pub` で外から見える名前を選びます。既定ではすべて非公開で、公開するものだけに印を付けます。Pythonのアンダースコアの慣習や、Javaの `public`/`private` と比べると、公開の範囲をより細かく、しかもコンパイラが守る形で決められます。

後半は品質を保つ仕組みの話です。依存関係の版の決め方、三種類のテスト、ドキュメント、整形とLint、そしてそれらを誰の手元でも同じ結果で再現する方法を扱います。Rustでは、これらの多くがCargoという一つの道具にまとまっています。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 第7回の確認：集計処理のレビュー |
| 15〜40分 | package・crate・module、公開範囲、`use` と再公開、依存関係 |
| 40〜65分 | 単体テスト・統合テスト・ドキュメントテスト、整形、Clippy |
| 65〜105分 | 演習：`app` module で CLI の流れを組み立て、統合テストを通す |
| 105〜120分 | 品質確認の手順と、最終課題に向けた構成の確認 |

この回を終えると、次のことができるようになります。

- package・crate・module の違いを説明し、ファイルとモジュールの対応を読める。
- `pub`・`pub(crate)` と再公開で、公開APIと内部実装を分けられる。
- 依存の版の書き方、`Cargo.lock`、feature の役割を説明できる。
- 単体テスト・統合テスト・ドキュメントテストを、確かめたい入口に応じて使い分けられる。
- `clap` の derive で引数を宣言し、終了コードの約束をテストで固定できる。
- 整形・Lint・テストを、手順として再現できる形にまとめられる。

## 1. package・crate・module

三つの言葉は、大きいほうから次のように入れ子になっています。

| 単位 | 何か | 今回の例 |
| --- | --- | --- |
| package | `Cargo.toml` 一つで管理される単位。crate を一つ以上含む | `logsum`（`solutions/reference`） |
| crate | コンパイルの単位。ライブラリ crate は一つまで、バイナリ crate は複数 | `src/lib.rs`（ライブラリ）、`src/main.rs`（バイナリ） |
| module | crate の中の名前の区切り。木の形に入れ子になる | `line`、`model`、`error`、`parse`、`summary`、`sink`、`query`、`cli`、`output`、`app` |

Pythonでは、ファイルが自動的にモジュールになり、ディレクトリと `__init__.py` がパッケージになります。Javaでは、ディレクトリの構造とパッケージ名を一致させ、配布単位は JAR です。Rustでは、ファイルを置いただけではモジュールになりません。親のモジュールに `mod parse;` と書いて、初めて `parse.rs` がモジュールの木に加わります。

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
| `src/lib.rs` | `mod parse;` | `src/parse.rs` |
| `src/lib.rs` | `mod query;` | `src/query.rs`（または `src/query/mod.rs`） |
| `src/query.rs` | `mod rank;` | `src/query/rank.rs` |

配布コードは、十の module をすべて `src/` 直下のファイルに置いています。一つのファイルが数百行を超えたり、module の中にさらに区切りが欲しくなったりしたら、三行目の形でディレクトリに分けます。

![入力から出力まで、責任の境界を読む。main / cli：引数の宣言と解析・終了コード。app：読み込み・集計・抽出・出力をつなぐ。parse / summary / query / output：判断の中身。入出力は引数で受け取る](figures/module-boundaries.png)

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

![内部の構成と、公開する名前を分ける。module（pub mod）：line / model / parse / summary / query / output / app。lib.rsの再公開（pub use）：Record・Level・Summary・Parsed・Policy・ParseError。module内の非公開：output::escape などの補助関数](figures/public-api.png)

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

配布コードの `lib.rs` は、各 module を `pub mod` で公開したうえで、よく使う型を `pub use model::{Level, Record};` のように crate の根へ再公開しています。利用者は `logsum::Record` と書けば足り、`Record` が `model` にあることを知らずに済みます。後で `model` を `types` に改名しても、`pub use` の一行を直せば利用者のコードは変わりません。

module まで `pub` にしているのは、講座の各回のテスト（`tests/lesson03.rs` など）がそれぞれの段階の関数を直接呼ぶためです。他人に配るライブラリなら、`pub mod` を `mod` に戻して入口を再公開だけに絞る選択もあります。どちらにするかは本回の設計課題で比べます。一方、`output.rs` の `escape` はJSON用の補助関数なので `pub` を付けていません。同じファイルの `#[cfg(test)] mod tests` からは呼べるので、単体テストはそこに置いています。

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

一つのpackageに `src/lib.rs` と `src/main.rs` の両方を置くと、ライブラリcrateとバイナリcrateが一つずつできます。バイナリ側からは、ライブラリを外部のクレートと同じように `logsum::app::run` と呼びます。package名の `-` は、コードの中では `_` に読み替えます（`log-summary` なら `log_summary`）。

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

配布コードの統合テストでは、`Command::new(env!("CARGO_BIN_EXE_logsum"))` として、Cargo がビルドしたこのpackageの実行ファイルを起動しています。`CARGO_BIN_EXE_<名前>` は統合テストのコンパイル時にだけ Cargo が渡す環境変数で、`env!` がその値をコンパイル時に埋め込みます。

配布コードの `app::run` と `app::report` が出力先を `&mut dyn Write` で受け取っているのも、同じ理由です。`output.rs` の単体テスト `json_without_top` は、`Vec<u8>` に書かせて文字列を比べています。

`src/bin/` に置いたファイルは、それぞれ別のバイナリcrateになります。動作例の `examples/demo/src/bin/` にある三つのプログラムがその例で、`cargo run --bin semver` のように名前で選んで実行します。複数のバイナリがあるときは、`Cargo.toml` の `default-run` で `--bin` を省いたときの既定を決めます。

## 6. 依存関係：版の範囲、`Cargo.lock`、feature

外部のクレートは、`Cargo.toml` の `[dependencies]` に名前と版の要求を書いて使います。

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

動作例の [semver](../examples/demo/src/bin/semver.rs) は、この規則を小さく写したもので、候補の版のどれが要求を満たすかを表示します。この講座の `logsum` は、`anyhow`・`thiserror`・`clap`（第9回から `rayon`、第10回から `tokio`）をすべて `=` で固定しています。教材の出力やエラーメッセージが、依存の版の更新で変わらないようにするためです。ライブラリとして配るクレートでは、利用者側の版の選択を狭めすぎないよう、`^` の範囲で書くのが普通です。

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

依存は便利ですが、一つ足すとその依存先の依存も一緒に入ってきます。`clap` を一つ足しただけで、`Cargo.lock` には `clap_builder`・`clap_derive`・`anstream` など十数個が並びます。`cargo tree` で依存の木を表示し、何がどこから入っているかを確かめられます。講座のCIは、ネットワークに頼らずに再現できるよう、最初に [fetch-deps.py](../../../shared/scripts/fetch-deps.py) で `Cargo.lock` どおりの版を取得してから `--offline --locked` でビルドしています。依存を足すかどうかは、手で書く量、保守の状況、ライセンス、ビルド時間を比べて決めます。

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

統合テストは `tests/` に置き、クレートの外から公開APIだけを使います。配布コードの [requirements.rs](../solutions/reference/tests/requirements.rs) がそれで、さらに `env!("CARGO_BIN_EXE_logsum")` で実行ファイルのパスを得て、CLIを別のプロセスとして起動しています。終了コード、標準出力、標準エラーの三つを確かめられるのは、この形だけです。

ドキュメントテストは、`///` や `//!` の中に書いたコードブロックです。`cargo test` が一つずつ別のプログラムとしてコンパイルして実行します。文書の例が古くなって動かなくなる、という問題を防げます。配布コードの `lib.rs` の先頭（`//!`）にある `parse_text` と `Summary` の例は、そのままテストとして実行されます。

Pythonの pytest や doctest、Javaの JUnit に相当する道具が、Rustでは言語とCargoに最初から入っています。テストのための追加のパッケージは要りません。

## 8. コマンドライン引数：手書きから clap へ

第7回までの `logsum` は、引数を受け取りませんでした。今回、読むファイル・不正な行の扱い・抽出の基準・出力形式を引数で選べるようにします。まず標準ライブラリだけで書くと、どこが手間になるかを見ます。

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

オプションが一つ増えるたびに、`match` の腕・エラーの文言・使い方の表示の三か所を直す必要があります。`--top=5` の形や、`-h` の表示の整形まで手で書くと、本題の集計より長くなります。動作例の [args](../examples/demo/src/bin/args.rs) は、この形で `--json` と `--text` を受け付ける例です。

`logsum` では、この部分を clap で宣言します。構造体に `#[derive(Parser)]` を付け、フィールドに `#[arg(..)]` を書くと、解析器・`--help`・`--version`・誤りの報告が生成されます。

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

ドキュメントコメント `///` が、そのまま `--help` の説明になります。`--min-level` も同じ形で `LevelArg` という列挙型を受け取ります（完成例の [cli.rs](../solutions/reference/src/cli.rs)）。`model::Level` に直接 `ValueEnum` を付けず、CLI用の型を分けて `From<LevelArg> for Level` で変換しているのは、ライブラリの中心の型を引数解析の都合から切り離すためです。

`main.rs` は次の数行になります。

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

`Args::parse()` は、失敗するとプロセスを終了します。テストで解析だけを確かめたいときは、`Args::try_parse_from(["logsum", "a.log", "--top", "1"])` を使うと、終了せずに `Result<Args, clap::Error>` を返します。動作例の [clap_args](../examples/demo/src/bin/clap_args.rs) は、成功・必須引数の欠落・列挙にない値の三つを試します。

```text
paths=["app.log"] skip=true top=3
paths なし: MissingRequiredArgument
--min-level debug: InvalidValue
exit code: 2
```

Pythonの `argparse`（`add_argument`）、Rubyの `OptionParser`、Javaの picocli（`@Option` 注釈）と同じ役割です。違いは、宣言が型そのものであることです。`args.top` は最初から `usize` で、数への変換に失敗した入力は `main` に届きません。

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

終了コードは、成功が0、入力や出力の失敗が1、使い方の誤りが2、と分けています。2は clap が、1は `main` が返した `Err` を受けた標準ライブラリが決めます（`main` が `Result` を返すと、`Err` のとき終了コード1になります）。シェルスクリプトやCIは、この数字で失敗の種類を判断します。

よくある誤解は、`#[derive(Parser)]` の構造体はライブラリの外に置くべきだと思い込むことです。`logsum` は `cli.rs` をライブラリに置き、`app::run(&Args, ..)` が `Args` を受け取ります。こうすると統合テストだけでなく、`Args::try_parse_from` で作った値を `app::report` に渡す単体テストも書けます。バイナリに残すのは `Args::parse()` という、実際のコマンドラインを読む一行だけです。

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

`rust-version` は、そのクレートが動く最小の Rust の版を宣言するものです。それより古い Rust でビルドしようとすると、Cargo が分かりやすいエラーを出します。edition 2024 だけなら Rust 1.85 以上で足りますが、講座のCIは 1.100.1 で検証しているので、`logsum` には `rust-version = "1.100"` を書いてあります。検証していない古い版で動くと宣言しないための値です。

## 12. 配布コードを読む

完成例は [solutions/reference/src/](../solutions/reference/src/lib.rs) にあります。今回新しく加わったのは `cli.rs`・`output.rs`・`app.rs` の三つで、他は第7回までの module です。

| ファイル | 役割 | 依存するもの | 加わった回 |
| --- | --- | --- | --- |
| `line.rs` | 一行を借用のまま分ける | なし | 第3回 |
| `model.rs` | `Level`・`Record`・`RunState` | `line` | 第4回 |
| `error.rs` | `ParseError`・`LoadError`（thiserror） | なし | 第5回 |
| `parse.rs` | テキストとファイルを `Parsed` に | `model`、`error` | 第5回 |
| `summary.rs` / `sink.rs` | 件数の集計と出力先の trait | `model`、`parse` | 第6回 |
| `query.rs` | 絞り込み・数え上げ・頻出メッセージ | `model` | 第7回 |
| `cli.rs` | `Args`（clap）、`LevelArg`、`Format` | `model`、`parse` | 第8回 |
| `output.rs` | `Report` をテキストかJSONで書く | `summary` | 第8回 |
| `app.rs` | 読み込みから出力までをつなぐ | 上のすべて | 第8回 |
| `main.rs` | 引数を解析して `app::run` を呼ぶ | `cli`、`app` | 第8回 |

依存の向きが一方向になっていることに注目します。`line` と `model` は何も知らず、`parse`・`summary`・`query` はその上に、`app` と `main` は端に置かれています。解析の規則を変えるなら `parse.rs` だけ、表示形式を変えるなら `output.rs` だけを見ればよい、という構成です。`lib.rs` の先頭のドキュメントには、この向きを図で書いてあります。

`app.rs` の四つの関数は、責任の大きさが段階的になっています。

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

`report` は読み込み済みの `Parsed` を受け取り、ファイルに触れません。`run` は `merge(load_all(args)?)` を `report` に渡すだけです。読み込みと出力を分けておくと、第9回で `load_all` を並行版に替えても `report` は変わりません。

依存の向きを保つために、trait を使って向きを逆にすることもできます。集計の側が「入力から行をもらう」という trait を定義し、ファイルを読む側がそれを実装すれば、集計はファイルの存在を知らずに済みます。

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

第6回の `SummarySink` は、出力の側でこれと同じことをしていました。第10回では、入力の側に `Fetch` という trait を置き、ファイルの代わりに遅延を持つ偽の入力を差し込みます。

`report` でよくある誤りは、`--min-level` で絞った記録で `Summary` も作ってしまうことです。件数の集計は全件、頻出メッセージの抽出だけが絞り込みの対象です。テスト `top_and_min_level` は、`--min-level error` でも `WARN=2` が表示されることでこの誤りを見つけます。

`main.rs` でよくある誤りは、`out.flush()` の結果を無視することです。標準出力がパイプで、受け手が先に終了していると、`flush` で初めて書き込みの失敗が分かることがあります。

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

動作例には、本文の節に対応する実行プログラムが四つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [semver](../examples/demo/src/bin/semver.rs) | 6 | `^`・`~`・`=` が許す版の範囲 |
| [features](../examples/demo/src/bin/features.rs) | 6 | `#[cfg(feature)]`、`cfg!`、`CARGO_PKG_*` |
| [args](../examples/demo/src/bin/args.rs) | 8 | 手書きの引数解析と終了コード |
| [clap_args](../examples/demo/src/bin/clap_args.rs) | 8 | `Args::try_parse_from` と `clap::Error` の種類 |

## 13. テストは何を確かめているか

統合テスト [requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、どれもバイナリを `std::process::Command` で起動し、`tests/fixtures/` の入力に対する標準出力・標準エラー・終了コードを確かめます。関数の名前やシグネチャに依存しないので、内部の構成を変えても同じテストで確かめられます。加えて、`output.rs` に単体テストが2件、`lib.rs` にドキュメントテストが1件あり、第3〜7回の回帰テスト（`tests/lesson03.rs`〜`lesson07.rs`）も同じ package で動きます。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `text_report` | 件数の行と、頻出メッセージ3件 | 頻出の並び順を件数だけで決める | 授業内 |
| `top_and_min_level` | `--min-level error` でも件数は全件 | 絞り込んだ記録で集計する | 授業内 |
| `json_report` | `--format json` で1行のJSON | 形式の分岐を忘れる | 授業内 |
| `broken_line_stops_with_exit_1` | 終了コード1、標準出力は空、標準エラーに行番号 | 部分的な結果を出力する | 授業内 |
| `skip_continues` | `--skip` で `rejected=1`、`--top 0` で頻出なし | `Policy` を渡し忘れる | 授業内 |
| `usage_error_exit_2` | 引数なしで終了コード2 | `paths` を必須にしない | 授業内 |
| `multiple_files_are_merged` | 二つのファイルを合算し `files=2` | 最初のファイルしか読まない | 事後課題 |
| `missing_file_names_path` | ないファイルで終了コード1、標準エラーにパス | 文脈を付けずに `?` で返す | 事後課題 |
| `unknown_format_is_usage_error` | `--format xml` で終了コード2 | 形式を文字列で受けて後で調べる | 事後課題 |
| `version_flag` | `--version` が `logsum 0.8` で始まる | `#[command(version)]` を外す | 事後課題 |

`starter` の初期状態では `usage_error_exit_2` だけが成功します。引数の解析は `cli.rs` と `main.rs` に配布済みで、`app::run` を呼ぶ前に clap が終了させるからです。この1件の成功を、未実装の部分の完成と取り違えないように注意します。

事後課題の後半2件は、`app.rs` を書かなくても `cli.rs` の宣言だけで成功します。それでも残しているのは、宣言を変えたときに振る舞いが変わったことを知らせる回帰テストとしてです。たとえば `format` を `String` に変えると、`--format xml` は解析を通り、`report` の中で別の失敗になります。終了コードが2から1に変わることを、このテストが見つけます。

## 14. 演習・事後課題・設計課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。対象は `src/app.rs` の `merge`・`load_all`・`report`・`run` の四つで、`cli.rs` と `output.rs` は配布済みです。`starter` の初期状態では、`cargo check` は成功し、`cargo test --test requirements` は1件成功・5件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。前回までの回帰テストはすべて成功します。

```sh
cd lectures/08-project-structure-and-quality/exercises/starter
cargo test --locked --test requirements text_report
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

事後課題は、残りの統合テストを通したうえで、`--format csv` を加えることです。値の追加を `cli.rs` の `Format` で受け、`output.rs` に `write_csv` を足し、`app::report` で分岐させます。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、`logsum` を他のプログラムから使うライブラリとして見直します。今の `lib.rs` はすべての module を `pub mod` で公開しています。CLIを経由せずに「パスの一覧から `Summary` を得る」入口を一つ作るとしたら、どの名前を公開し、どの module を `pub(crate)` に下げるかを決めます。手順は [設計課題の説明](../exercises/README.md#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- モジュールは `mod` で宣言して初めて存在する。項目は既定で非公開で、`pub`・`pub(crate)` と `pub use` で公開する名前を選ぶ。
- 判断の中身はライブラリに、外の世界との接続は `main` に置く。依存の向きを一方向にすると、変更の影響範囲が読める。
- 版の要求・`Cargo.lock`・`--locked`・Rust の版の固定で、誰の手元でも同じ結果を再現する。テストは単体・統合・ドキュメントの三つの入口から確かめる。

今回扱わなかったものもあります。ワークスペースによる複数packageの管理、ビルドスクリプト（`build.rs`）、手続き的マクロの書き方（`#[derive(Parser)]` は使う側だけを扱いました）、crates.io への公開は、発展編の内容です。

次回は並行処理です。今回の `load_all` は、複数のファイルを一つずつ順に読みました。これを同時に読むとき、`Args` や読み込み結果をどうスレッドへ渡し、結果をどう集めるかを考えます。`report` と `output` は変えずに、`load_all` の中身だけを差し替えます。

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

# 第11回 講義テキスト：AI協働の要求定義と実装委任

Author: Tomoyuki Kano

作成日: 2026-12-14 / 120分 / Rust edition 2024 / rustc 1.100.1

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

第10回までで、`logsum` は複数のファイルを読み、検証し、集計し、テキストかJSONで出力するCLIになりました。第10回の総合レビューでは、改善候補の一覧を作りました。第11〜13回では、その中から一つを選び、生成AIと協働して最終課題として仕上げます。今回の問いは「AIへ何を委ね、何を仕様と検証の基準として人の手に残すか」です。

題材にする改善候補は次のものです。

> CIで `logsum` を実行しても、ERROR の記録があるかどうかが終了コードに出ない。ERROR があればジョブを失敗にしたい。

これを `--fail-on LEVEL` というオプションとして実装します。コードの量は百行に満たない小さな変更です。それでも、何を「満たした」とみなすかを決めずにAIへ渡すと、もっともらしい実装がいくつも返ってきて、どれを採用してよいか判断できなくなります。今回は、実装の前に要求・既存の契約・設計の判断・受け入れテストを書き、それを基準にAIの提案を受け取る手順を扱います。

この回から、MDES（Manifest・Design・Evolve・Sustain）という開発の進め方を使います。社内標準の名前ですが、内容はこの本文の中で説明するので、標準の文書を読まなくても演習を進められます。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 総合レビューの改善候補から題材を選ぶ。AIに任せる作業と人が持つ判断 |
| 15〜35分 | Manifest：問題・非目標・受け入れ条件。既存の契約を書き出す |
| 35〜55分 | Design：終了コードと判定の位置。ADR に代替案を残す |
| 55〜100分 | 演習：受け入れテストを読み、AIへの依頼文を書き、`gate` を実装する |
| 100〜120分 | 差分を契約に照らす手順と、第12回への引き継ぎ |

この回を終えると、次のことができるようになります。

- 機能名から問題に戻り、非目標と受け入れ条件を含む Manifest を書ける。
- 変更前の外部契約（終了コード・標準出力・標準エラー）を一覧にし、変えないものを明示できる。
- 設計の分かれ道を ADR に残し、選ばなかった案とその理由を説明できる。
- 受け入れテストを実装から独立して書き、凍結（sha256）して、実装の都合で書き換えられないようにできる。
- AIへの依頼文に、役割ごとに選んだ文脈を入れ、受け取った提案を採用する前の手順を決められる。

## 1. AIに任せる作業と、人が持つ判断

生成AIには、コードの案、テストの候補、エラーメッセージの説明、差分の要約、レビューの観点の洗い出しを頼めます。Rustのように型の規則が厳しい言語では、コンパイルの通る形を探す作業をAIに任せると、学習者の時間が大きく浮きます。

一方で、AIの提案には「この変更は何を満たせば採用してよいか」が含まれていません。依頼した側がその基準を持っていなければ、AIが返した振る舞いがそのまま仕様になります。今回の `--fail-on` で言えば、「ERROR があれば終了コードを変える」という一文から、次のような違いのある実装がすべて出てきえます。

| 分かれ道 | 案A | 案B |
| --- | --- | --- |
| 終了コード | 1（既存の失敗と同じ） | 3（新しい値） |
| 判定の時期 | 集計の結果を出力してから | 基準を超えたらすぐ終了 |
| 不正な行（`--skip`） | 数えない | 「壊れた行は危ない」として数える |
| 読み込みの失敗との関係 | 読み込みの失敗（1）を優先 | 判定（3）を優先 |
| JSON 出力 | 変えない | 判定の結果を足す |

どれもコンパイルは通り、単純な例では動きます。どれを選ぶかは利用者の要求と既存の契約から決まり、AIには決められません。この表の左の列を選んだ理由を説明できることが、今回の到達点です。

![要求から、独立した採用基準を作る。利用者の問題：CIで重大な記録を見落としたくない。保存する契約：レポートと終了コード0・1・2を変えない。採用の基準：凍結した10件のテストと終了コード3](figures/requirements-contract.png)

よくある誤解は、AIへの依頼文を詳しく書けば正しい実装が返ってくると思い込むことです。依頼文に何を書くかは大事ですが、それだけでは足りません。返ってきた提案が要求を満たすかどうかを、依頼文とは別の基準（受け入れテスト）で確かめる必要があります。依頼文とテストが同じ誤解から作られると、誤った実装がテストに合格します。第12回で、この落とし穴を実際の提案で確かめます。

役割を分けると次のようになります。

| 作業 | AIに任せられること | 人が持つこと |
| --- | --- | --- |
| 要求 | 要求文の言い換え、抜けている観点の指摘 | 何を解き、何を解かないか（非目標）の決定 |
| 設計 | 代替案の列挙、各案の利点と欠点の説明 | 採用する案の決定と、その理由の記録 |
| テスト | テスト候補の提案、境界値の洗い出し | 期待値が要求から来ていることの確認、凍結 |
| 実装 | コードの案、コンパイルエラーの解消 | 差分を読み、契約に照らして採用するかの判断 |
| 検証 | 失敗の原因の推測、最小の反例の候補 | 実行した範囲と結果を、そのまま報告すること |

Python・Ruby・Javaで AI の補完やチャットを使ってきた経験は、そのまま役に立ちます。違いがあるとすれば、Rustではコンパイラが型・所有権・網羅性を検査するので、「動かしてみないと分からない誤り」の一部が実行前に見つかることです。逆に言えば、コンパイルが通ったことは「要求を満たした」ことを意味しません。`--fail-on` の分かれ道はすべて、コンパイラから見ればどちらでもよい選択です。

## 2. MDES：この3回の進め方

MDES は、変更を四つの相で進める開発の型です。社内標準として定義されていますが、考え方は一般的なもので、要点は次のとおりです。

| 相 | 問い | この講座での成果物 | 扱う回 |
| --- | --- | --- | --- |
| Manifest | 何を解き、何を解かないか | 問題・非目標・受け入れ条件を書いた Manifest | 第11回 |
| Design | どう解くか。ほかの解き方と比べてなぜそれか | ADR（設計の判断の記録）、テストの設計 | 第11回 |
| Evolve | 作って確かめる | 凍結した受け入れテスト、実装、検証の記録 | 第11〜12回 |
| Sustain | 統合し、使い続けられる形で残す | レビュー（T-RDE）、リリースノート、運用の記録、次の Manifest | 第13回 |

四つの相は一度ずつ順に通るものと決まってはいません。Design で前提の誤りに気付けば Manifest に戻り、Evolve でテストが書けない要求に気付けば Design に戻ります。大事なのは、戻ったときに理由をどこかに書き残すことです。書き残さないと、仕様がいつの間に変わったのかを後から追えなくなります。

T-RDE は、Sustain の入り口で行うレビューの名前です。変更が元の Manifest・Design・テストから「意味の上で」どう変わったかを、保存されたもの・変換されたもの・補われたもの・未解決のもの・逸脱のリスク・次の更新の六つの観点で記録します。コードの良し悪しを採点するレビューとは目的が違い、「元の要求より強い主張をしていないか」「確かめていないことを確かめたように書いていないか」を見ます。詳しくは第13回で扱います。

よくある誤解は、MDES を「書類を増やす手順」と思い込むことです。Manifest も ADR も、今回の題材なら数十行です。書く目的は、AIや他人に作業を渡したときに、何を基準に結果を受け取るかを先に決めておくことにあります。書いておけば、AIの提案を「なんとなく良さそう」ではなく、基準に照らして採用か不採用かを判断できます。

## 3. Manifest：機能名から問題へ戻る

「`--fail-on` を付けたい」は、機能の名前です。機能の名前から始めると、なぜそれが必要か、どこまでやれば足りるかが曖昧なまま実装に進みます。Manifest では、いったん問題に戻ります。

````text
# Manifest: logsum の結果でCIを止められるようにする

## 問題
CI で logsum を実行しても、ERROR の記録の有無が終了コードに表れない。
現状は標準出力を grep して判定しており、出力の形式を変えるたびに CI が壊れる。

## 利用者
- CI の設定を書く開発者（終了コードで判定したい）
- 既存の利用者（スクリプトから logsum の標準出力や終了コードを使っている）

## 価値仮説
終了コードで判定できれば、出力の形式に依存しない CI を書ける。

## 受け入れ条件
1. 指定したレベル以上の記録が一件でもあれば、結果を出力したあと、0・1・2 以外の終了コードで終わる。
2. 指定しなければ、終了コード・標準出力・標準エラーは今と同じ。
3. 読み込みの失敗（終了コード1）と使い方の誤り（2）は、今と同じ意味を保つ。
4. --skip で読み飛ばした行は、レベルが確定していないので数えない。
5. 複数ファイル、--mode、--timeout-ms のどの経路でも同じ判定になる。

## 非目標
- 件数のしきい値（「ERROR が3件以上なら」）は扱わない。
- レベルごとに別の終了コードを返すことはしない。
- 出力の形式（テキスト・JSON）は変えない。

## 撤退条件
既存の利用者の終了コードを変えずに実現できないと分かったら、別コマンドとして切り出す。
````

いくつかの項目に注目します。

受け入れ条件の2と3は、新しい機能のための条件ではなく、既存の利用者を守るための条件です。AIに機能の追加を頼むと、新しい振る舞いの説明に集中し、既存の振る舞いを保つことは書かれないまま変えられがちです。守るものを先に書いておくと、それが受け入れテストになります。

非目標は「やらないこと」の一覧です。しきい値やレベルごとの終了コードは、どれも自然な拡張なので、AIが気を利かせて実装してくることがあります。非目標に書いておけば、その提案は「範囲を超えている」として断れます。範囲を超えた変更は、良い変更であっても別の Manifest として扱います。

撤退条件は、どこまで行ったら諦めるかの約束です。小さな変更では書かないこともありますが、既存の利用者がいる道具では「互換性を壊してまでやるか」を先に決めておくと、実装の途中で迷いません。

Pythonの `argparse` で書いたCLIでも、Rubyの `OptionParser` でも、Javaの picocli でも、この Manifest はそのまま使えます。Manifest は言語に依存しない文書で、言語の違いが現れるのは次の Design からです。

## 4. 既存の契約を、変更前に書き出す

変更の前に、今の `logsum` が外に対して何を約束しているかを書き出します。ここでいう契約は、関数のシグネチャよりも外側、つまり利用者がCLIとして観察できる振る舞いです。

| 状況 | 終了コード | 標準出力 | 標準エラー | 決めている場所 |
| --- | --- | --- | --- | --- |
| 正常に集計できた | 0 | 件数の行と頻出メッセージ（またはJSON） | 空 | `app::run`、`output` |
| 不正な行で止まった（`--skip` なし） | 1 | 空 | 行番号つきの理由 | `parse::load`、`anyhow` |
| ファイルが読めない | 1 | 空 | パスつきの理由 | `parse::load`、`anyhow` |
| 出力に失敗した | 1 | 途中まで | 理由 | `app::report`、`main` の `flush` |
| 引数の誤り | 2 | 空 | 使い方 | clap |

この表は、第5回から第10回までの教材とテストにすでに書かれています。ただ、ばらばらの場所に書かれているので、変更の前に一枚にまとめます。AIへの依頼文にも、この表をそのまま入れます。

終了コード1と2は、それぞれ別の仕組みから来ています。1は `main` が `Err` を返したときに標準ライブラリが決め、2は clap が引数の解析に失敗したときに `process::exit(2)` で決めます。今回は3を新しく使うので、`main` が終了コードを直接返せる形に変えます。

<!-- standalone -->
```rust
use std::process::ExitCode;

// main が Result を返すと、Err のとき標準ライブラリが Debug 表示をして終了コード 1 で終わる。
// Ok の中身は Termination を実装していればよい。ExitCode を入れれば、成功時の終了コードを選べる。
fn run(input: &str) -> Result<ExitCode, String> {
    if input.is_empty() {
        return Err("入力がありません".to_string()); // 終了コード 1
    }
    let errors = input.lines().filter(|l| l.starts_with("ERROR|")).count();
    println!("ERROR={errors}");
    // 出力を終えてから、判定を終了コードに反映する
    Ok(if errors > 0 { ExitCode::from(3) } else { ExitCode::SUCCESS })
}

fn main() -> Result<ExitCode, String> {
    // ERROR 行がない入力なので終了コード 0。"INFO|a\nERROR|b" に変えると 3 で終わる
    run("INFO|a\nWARN|b")
}
```

この例は `ERROR=0` を出力して終了コード0で終わります。入力を `"INFO|a\nERROR|b"` に変えると `ERROR=1` を出力して終了コード3で終わり、シェルでは `echo $?` で確かめられます。`main` の戻り値の型を `Result<(), E>` から `Result<ExitCode, E>` に変えても、`Err` のときの終了コード1は変わりません。既存の契約を保ったまま、新しい終了コードを足せる形です。

<!-- compare -->
```python
import subprocess
import sys

# Python では sys.exit(n) で終了コードを決める。テストからは subprocess で観察する
code = "import sys\nprint('ERROR=1')\nsys.exit(3)"
result = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True)
print(result.returncode, result.stdout.strip())
assert result.returncode == 3
```

Pythonでは、どこからでも `sys.exit(3)` を呼べます。Rustの `std::process::exit(3)` も同じで、どこからでも呼べます。ただし `process::exit` はその場でプロセスを終わらせるので、まだ書き出していない出力や、`Drop` による後始末が実行されません。`main` から `ExitCode` を返す形なら、`main` の中の値がすべて片付けられてから終了します。第12回では、AIの提案がこの違いで契約を破る例を扱います。

よくある誤解は、終了コードは「0か0以外か」しか意味を持たないと思い込むことです。シェルの `if` や CI の成否は0かどうかで決まりますが、スクリプトは `case $?` で値を区別できます。`grep` は「見つからない」を1、「エラー」を2で返し、利用者はそれを使い分けています。`logsum` でも、「ファイルが読めなかった」（1）と「ERROR があった」（3）は利用者にとって対処が違うので、別の値にします。

## 5. Design：判定をどこに置くか

Manifest が決まったら、解き方を設計します。分かれ道は第1節の表のとおりで、ここでは主な三つを検討します。

一つ目は終了コードの値です。1を使うと、既存の「読み込みの失敗」と区別できなくなり、受け入れ条件3を破ります。2は clap の使い方の誤りと重なります。そのため3を使います。3以上の値に慣習的な意味はほとんどなく、126以上はシェルが特別な意味（実行できない、シグナルで終了）に使うので避けます。

二つ目は判定の時期です。基準を超えた時点で終了すれば処理は速く終わりますが、集計の結果が出力されません。CIのログに結果が残らないと、なぜ失敗したかを調べる手がかりがなくなります。受け入れ条件1は「結果を出力したあと」と書いているので、判定は出力の後に置きます。

三つ目は、読み込みの失敗との優先順位です。不正な行で止まったとき、読めたところまでで ERROR を数えて3を返すこともできます。しかし、それでは部分的な結果に基づいて判定することになります。第9回から続く「一つでも失敗したら部分的な結果を成功として返さない」という方針に合わせ、読み込みの失敗（1）を優先します。

この三つを型で表すと次のようになります。

<!-- standalone -->
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Info,
    Warn,
    Error,
}

// 判定の結果。読み込みの失敗はここに含めない（Result の Err で表し、判定まで進まない）
#[derive(Debug, PartialEq)]
enum Verdict {
    Pass,
    Fail { level: Level, count: usize },
}

impl Verdict {
    fn exit_code(&self) -> u8 {
        match self {
            Verdict::Pass => 0,
            Verdict::Fail { .. } => 3, // 1 と 2 は既存の意味のまま残す
        }
    }
}

fn judge(levels: &[Level], fail_on: Option<Level>) -> Verdict {
    let Some(level) = fail_on else {
        return Verdict::Pass; // 指定しなければ既存の利用者と同じ振る舞い
    };
    // Level は Ord を derive しているので、>= で「その重要度以上」を比べられる
    match levels.iter().filter(|&&l| l >= level).count() {
        0 => Verdict::Pass,
        count => Verdict::Fail { level, count },
    }
}

fn main() {
    let levels = [Level::Info, Level::Warn, Level::Error];
    let verdict = judge(&levels, Some(Level::Warn));
    println!("{verdict:?} -> exit {}", verdict.exit_code());
    assert_eq!(judge(&levels, None), Verdict::Pass);
}
```

`Verdict` に読み込みの失敗を含めていないことに注目します。失敗は `Result` の `Err` で表し、`?` で `main` まで運ばれるので、判定の関数は「読み込めた場合」だけを考えればよくなります。三つ目の分かれ道（失敗の優先）が、型の構造として表れています。

`Level` の比較に `>=` を使えるのは、第4回で `Level` に `PartialOrd` と `Ord` を derive し、variant を重要度の低い順に並べたからです。この並び順は第4回の契約の一部で、今回の設計はそれに依存しています。variant の順を入れ替えると `--fail-on` の意味が変わるので、ADR に「依存している既存の決定」として書いておきます。

## 6. ADR：決めたことと、捨てた案を残す

ADR（Architecture Decision Record）は、設計の判断を一つずつ記録する短い文書です。何を決めたかだけでなく、そのとき何を知っていて、どの案を比べ、なぜ他の案を捨てたかを書きます。

````text
# ADR-0001: --fail-on の判定は出力の後に行い、終了コード3で伝える

## 状況
CI で ERROR の有無を終了コードで判定したい（Manifest 参照）。
既存の終了コードは 0（成功）・1（読み込み・出力の失敗）・2（使い方の誤り）。

## 決定
- 新しい終了コード 3 を使う。
- 判定は集計結果を標準出力に書き終えてから行う。
- 読み込みの失敗は判定より優先する（1 を返し、判定しない）。
- 数えるのは受け付けた記録だけ。--skip で読み飛ばした行は数えない。
- 判定の理由は標準エラーに一行で書く。標準出力の内容は変えない。

## 検討した代替案
- 終了コード 1 を使う：読み込みの失敗と区別できず、既存のスクリプトの意味を変える。不採用。
- 基準を超えたらすぐ終了する：結果が CI のログに残らない。不採用。
- 読み飛ばした行を ERROR 相当として数える：「安全側」に見えるが、レベルの分からない行を
  ERROR と断定することになり、--skip の意味（その行を無視する）と矛盾する。不採用。

## 依存している既存の決定
- Level の variant の順（第4回）：重要度の比較に Ord を使う。

## 結果
- main の戻り値を anyhow::Result<ExitCode> に変える。
- 判定を gate module に分け、app::run が Verdict を返す。
````

ADR の価値は「検討した代替案」にあります。三つ目の案（読み飛ばした行を数える）は、もっともらしい理由が付いているので、AIが提案してきたときに受け入れてしまいがちです。ADR に「なぜ捨てたか」が書いてあれば、提案を見た時点で断れます。第12回では、まさにこの案を採用した提案を扱います。

よくある誤解は、ADR は大きなアーキテクチャの変更にだけ書くものだと思い込むことです。今回の判断は小さく見えますが、後から「なぜ1ではなく3なのか」「なぜ壊れた行を数えないのか」と聞かれたとき、答えがコードのどこにも書かれていません。コードは「何をするか」を表し、ADR は「なぜそうして、なぜ他の方法にしなかったか」を表します。

## 7. Test First：契約を外から書く

Design が決まったら、実装の前に受け入れテストを書きます。今回のテストは、すべてバイナリを外から起動して、終了コード・標準出力・標準エラーを確かめます。

```rust
/// tests/fixtures で logsum を起動する
fn logsum(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
        .output()
        .expect("logsum を起動できること")
}

#[test]
fn fail_on_error_exits_3_after_full_report() {
    let plain = logsum(&["app.log"]);
    let output = logsum(&["app.log", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(3));
    // 判定は出力の後。標準出力は --fail-on なしとまったく同じ
    assert_eq!(stdout(&output), stdout(&plain));
    // 理由は標準エラーに一行。レベルと件数を含める
    let message = stderr(&output);
    assert_eq!(message.lines().count(), 1, "{message}");
    assert!(message.contains("ERROR") && message.contains('3'), "{message}");
}
```

外から確かめる理由は二つあります。一つは、契約がCLIの振る舞いとして定義されているからです。利用者は `gate::judge` を呼ばず、`logsum app.log --fail-on error` を実行します。もう一つは、内部の設計をAIや実装者に任せられるようにするためです。関数名や型をテストが固定すると、AIの提案がテストに合わせて歪みます。外の振る舞いだけを固定すれば、内部は自由に設計してもらえます。

二つ目のテストは、期待値を「`--fail-on` なしの出力と同じ」と書いています。期待する出力の文字列を直接書くと、出力の形式を変えたときにこのテストまで直す必要が生じます。比較の形で書くと、このテストが確かめたいこと（判定が出力を変えない）だけを確かめられます。

期待値は、実装からではなく Manifest と ADR から決めます。実装を書いてから実行結果をコピーして期待値にすると、実装の誤りがそのまま期待値になります。AIにテストを書かせる場合も同じで、実装と同じ依頼の中でテストを書かせると、同じ誤解から実装とテストが作られます。

<!-- compare -->
```ruby
require "open3"

# Ruby では Open3.capture3 で標準出力・標準エラー・終了状態を受け取る
stdout, stderr, status = Open3.capture3("ruby", "-e", "puts 'ERROR=1'; warn '基準を超えた'; exit 3")
puts status.exitstatus
raise "unexpected" unless status.exitstatus == 3 && stdout == "ERROR=1\n" && !stderr.empty?
```

<!-- compare -->
```java
import java.io.IOException;

public class Main {
    // Java では ProcessBuilder で子プロセスを起動し、waitFor で終了コードを受け取る
    public static void main(String[] args) throws IOException, InterruptedException {
        Process process = new ProcessBuilder("java", "-version").redirectErrorStream(true).start();
        process.getInputStream().readAllBytes(); // 出力を読み切ってから待つ
        int code = process.waitFor();
        System.out.println("exit " + code);
        if (code != 0) throw new IllegalStateException("java -version failed");
    }
}
```

Rubyの `Open3`、Javaの `ProcessBuilder`、Pythonの `subprocess` は、どれも Rust の `std::process::Command` と同じ役割です。Rustの統合テストでは、`env!("CARGO_BIN_EXE_logsum")` が Cargo のビルドしたバイナリのパスを与えるので、テストの前に手でビルドする必要がありません。

テストは十件で、そのうち四件を `#[ignore]` で事後課題に回しています。

| テスト | 受け入れ条件 | 段階 |
| --- | --- | --- |
| `without_fail_on_errors_still_exit_0` | 2（既存の終了コードを保つ） | 授業内 |
| `fail_on_error_exits_3_after_full_report` | 1（出力の後に3） | 授業内 |
| `threshold_not_reached_exits_0` | 1（基準に届かなければ0） | 授業内 |
| `higher_levels_also_count` | 1（「以上」の意味） | 授業内 |
| `parse_failure_wins_over_fail_on` | 3（読み込みの失敗を優先） | 授業内 |
| `unknown_level_is_usage_error` | 3（使い方の誤りは2） | 授業内 |
| `skipped_lines_never_count` | 4（読み飛ばした行を数えない） | 事後課題 |
| `any_file_can_trigger` | 5（複数ファイル） | 事後課題 |
| `every_load_path_agrees` | 5（`--mode`・`--timeout-ms`） | 事後課題 |
| `json_output_is_unchanged` | 非目標（出力の形式を変えない） | 事後課題 |

受け入れ条件のすべてに、少なくとも一つのテストが対応しています。逆に、対応する受け入れ条件のないテストはありません。テストを足したくなったら、まず Manifest に条件を足すべきかを考えます。

## 8. 凍結：テストを書き換えずに実装を変える

受け入れテストを書いたら、ファイルの内容を sha256 で記録して凍結します。配布物では `contracts/acceptance.rs.in` が契約の原本で、`contracts/frozen.json` にその sha256 が書かれています。starter と完成例の `tests/requirements.rs` は、原本とバイト単位で同じでなければなりません。

```sh
cd lectures/11-ai-specification-and-delegation
sha256sum contracts/acceptance.rs.in
cmp contracts/acceptance.rs.in exercises/starter/tests/requirements.rs && echo same
```

凍結の目的は、実装がテストに合わないときに、テストのほうを書き換える誘惑を断つことです。AIに「テストが通るようにして」と頼むと、実装ではなくテストの期待値を変える提案が返ってくることがあります。変更したファイルの一覧に `tests/requirements.rs` が入っていれば、その時点でその提案は不採用です。

自分で足したいテストは、別のファイル（たとえば `tests/mine.rs`）に書きます。凍結した契約は「この講座として満たすべき最低限」で、自分のテストは「自分の実装の詳細を守るためのもの」です。役割の違うテストを別のファイルに分けておけば、どちらを変えたかが差分ですぐ分かります。

凍結した契約を変えてはいけないわけではありません。要求そのものが変わったとき、あるいは契約が要求を正しく表していなかったと分かったときは、改訂します。そのときは、前の sha256・改訂の理由・変えたテストを `frozen.json` に記録し、ADR を書きます。第13回では、この手順で契約を一度改訂します。改訂と「実装を通すための期待値の緩和」とを区別する基準は、理由が要求の側にあるか、実装の側にあるかです。

よくある誤解は、テストを凍結すると設計の自由がなくなると思い込むことです。今回の契約はCLIの外側だけを固定しているので、`gate` という module を作るかどうか、`Verdict` という型を使うかどうかは自由です。凍結しているのは「何を満たすか」で、「どう満たすか」は開いています。

## 9. AIへ渡す文脈を、役割で選ぶ

AIへの依頼文には、量ではなく役割で文脈を選んで入れます。ファイルを全部貼り付けると、AIは関係の薄い部分まで変えようとし、依頼した側は差分を読むのに時間がかかります。今回の依頼に必要な文脈は次の五つです。

| 役割 | 入れるもの | 入れる理由 |
| --- | --- | --- |
| 目的 | Manifest の問題と受け入れ条件 | 何を満たせば終わりかを伝える |
| 守るもの | 既存の契約の表（第4節）、非目標 | 変えてはいけない振る舞いを伝える |
| 判断済みのこと | ADR の決定と、捨てた案 | 検討済みの分かれ道を蒸し返させない |
| 合格の基準 | 凍結した受け入れテスト | 結果を自分で確かめられるようにする |
| 触ってよい範囲 | 変更してよいファイルと、変更してはいけないファイル | 差分を小さく保つ |

依頼文の例を示します。

````text
logsum（Rust 製の CLI）に --fail-on LEVEL を追加してください。

## 目的と受け入れ条件
（Manifest の「受け入れ条件」と「非目標」をここに貼る）

## 既存の契約（変えないこと）
（第4節の表をここに貼る）

## 設計の決定（ADR-0001）
- 終了コード 3。判定は出力の後。読み込みの失敗（1）を優先。
- --skip で読み飛ばした行は数えない（ERROR 相当として数える案は検討済みで不採用）。

## 合格の基準
tests/requirements.rs のすべてのテスト（cargo test -- --include-ignored）。
このファイルは凍結しています。変更しないでください。

## 変更してよい範囲
src/gate.rs、src/app.rs の run、src/main.rs、src/cli.rs の Args。
新しい依存クレートは追加しないでください。

## 返してほしいもの
- 変更の差分（unified diff）
- 各受け入れ条件をどのコードが満たすかの対応
- 確かめていないことの一覧
````

最後の「確かめていないことの一覧」は、AIに限らず、人に作業を頼むときにも有効です。返ってきた一覧が空なら、それ自体が疑う理由になります。実行していないテストや、試していない経路が必ずあるからです。

依頼文に入れてはいけないものもあります。APIキー・パスワード・顧客のデータ・社外秘のログは、AIのサービスに送った時点で手元の管理を離れます。`logsum` の検証に本番のログが必要なら、形式だけを保った架空のデータ（`tests/fixtures` のようなもの）を作って渡します。

<!-- standalone -->
```rust
// 依頼文に貼る前に、ログの本文を伏せる。形式（LEVEL|message）だけを保つ
fn mask(line: &str) -> String {
    match line.split_once('|') {
        Some((level, message)) => format!("{level}|{}", "x".repeat(message.chars().count().min(8))),
        None => "x".repeat(line.chars().count().min(8)), // 区切りのない行も長さだけ残す
    }
}

fn main() {
    let real = ["ERROR|顧客ID 12345 の決済に失敗", "INFO|起動しました", "壊れた行"];
    for line in real {
        println!("{}", mask(line));
    }
}
```

## 10. Prototype First と本実装を分ける

設計に自信が持てない点があるときは、本実装の前に小さな試作（Prototype）を作って確かめます。今回なら、「CI は終了コード3を失敗として扱うか」「`set -e` のシェルで3が返ったらどうなるか」が不確かな点です。

```sh
# CI の手順を手元で再現する試作。logsum の代わりに exit 3 する一行で試す
sh -c 'set -e; sh -c "echo files=1; exit 3"; echo "ここには来ない"'; echo "status=$?"
```

この試作で、`set -e` のもとでは0以外の終了コードで手順が止まり、外側に3が伝わることが分かります。分かったことは Manifest か ADR に書き、試作そのものは捨てます。

![試作の成果を、そのまま本実装にしない。Prototype：set -e のもとで3が伝わるかを試す。Designへ戻す：分かったことをADRに書き、試作は捨てる。本実装：凍結テストを先に置き、Test Firstで書く](figures/prototype-production.png)

Prototype と本実装を分ける理由は、試作の目的が「未知を減らすこと」で、品質を満たすことではないからです。試作のコードには、エラー処理の省略や決め打ちの値が入ります。それが本実装に混ざると、テストのない振る舞いが製品に入ります。AIに試作を頼んだ場合も同じで、試作の差分をそのまま本実装のブランチに取り込まず、分かったことだけを持ち帰ります。

よくある誤解は、AIが速くコードを書けるなら試作は不要だと思い込むことです。AIが速く書けるのは本実装も試作も同じで、試作の価値は書く速さではなく、捨てる前提で問いを一つに絞れることにあります。

## 11. 委任の単位と、採用までの手順

AIに頼む作業の単位は、「受け入れテストで合否が決まる一つの変更」にします。今回なら `--fail-on` 全体が一単位です。それより大きく（`--fail-on` としきい値を一度に）すると、テストが落ちたときにどちらの誤りかが分かりません。小さすぎる（`count_at_least` だけ）と、契約のテストでは合否が決まりません。

![依頼する作業と、変更する権限を分ける。渡す文脈：Manifest・ADR・凍結テスト・対象の関数。任せる範囲：gate.rsの二つの関数と、その単体テスト。人が持つ判断：契約の変更・依存の追加・採否](figures/delegation-boundary.png)

提案を受け取ってから採用するまでの手順を、先に決めておきます。

| 順 | 手順 | 確かめること |
| --- | --- | --- |
| 1 | 差分の変更ファイルを見る | 凍結した契約と、範囲外のファイルが変わっていない |
| 2 | `cargo build` と `cargo clippy --all-targets -- -D warnings` | コンパイルと Lint が通る |
| 3 | `cargo test -- --include-ignored` | 凍結した契約が全件通る。事後課題の4件も含める |
| 4 | 差分を読む | ADR で捨てた案が入っていない。非目標の機能が入っていない |
| 5 | 確かめていないことを書く | 実行していない経路、試していない環境 |

三番目の `--include-ignored` を忘れると、事後課題の四件が実行されません。授業内の六件だけが通った状態を「契約を満たした」と報告するのは、確かめた範囲より強い主張です。第12回では、授業内の六件は通るのに `--include-ignored` で一件だけ落ちる提案を扱います。

四番目の「差分を読む」は、テストでは見つからない問題を見つける手順です。たとえば、不要な `clone` が入っていても、テストは通ります。テストが確かめるのは振る舞いで、効率や読みやすさまでは確かめないからです。

## 12. 配布コードを読む

完成例は [solutions/reference/src/gate.rs](../solutions/reference/src/gate.rs) にあります。第10回の `logsum` に、`gate` module と `--fail-on` 引数が加わりました。

| ファイル | 変更 | 対応する決定 |
| --- | --- | --- |
| `cli.rs` | `fail_on: Option<LevelArg>` を追加 | 知らないレベルは clap が2で断る |
| `gate.rs`（新規） | `Verdict`、`count_at_least`、`judge` | 判定を一か所にまとめる |
| `app.rs` | `run` が `anyhow::Result<Verdict>` を返す | 出力の後に判定。読み込みの失敗は `Err` |
| `main.rs` | `anyhow::Result<ExitCode>` を返す | 理由を標準エラーに書き、3で終わる |
| `tests/fixtures/junk.log`（新規） | 本文に ERROR を含む不正な行 | 読み飛ばした行を数えないことの確認 |

`gate.rs` の中心は二つの関数です。

```rust
/// minimum 以上の重要度を持つ記録の件数
///
/// 数えるのは受け付けた記録（Record）だけ。--skip で読み飛ばした行は、
/// 本文に ERROR と書いてあってもレベルが確定していないので数えない
pub fn count_at_least(records: &[Record], minimum: Level) -> usize {
    records.iter().filter(|record| record.level >= minimum).count()
}

/// 読み込み結果と --fail-on の指定から判定する。指定がなければ常に Pass
pub fn judge(parsed: &Parsed, fail_on: Option<Level>) -> Verdict {
    let Some(level) = fail_on else {
        return Verdict::Pass;
    };
    match count_at_least(&parsed.records, level) {
        0 => Verdict::Pass,
        count => Verdict::Fail { level, count },
    }
}
```

`count_at_least` の引数は `&Parsed` ではなく `&[Record]` です。読み飛ばした行（`parsed.rejected`）に触れられない型にしておくと、「数えない」という決定が関数のシグネチャに表れます。

`app::run` は、出力の後で判定します。

```rust
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<Verdict> {
    let parsed = merge(load_all(args)?);       // 読み込みの失敗はここで Err（終了コード1）
    report(args, &parsed, out)?;               // 出力の失敗もここで Err
    Ok(judge(&parsed, args.fail_on.map(Level::from))) // 判定は最後
}
```

`main` は、判定を終了コードに変えます。

```rust
fn main() -> anyhow::Result<ExitCode> {
    let args = Args::parse();
    let mut out = io::stdout().lock();
    let verdict = app::run(&args, &mut out)?;
    out.flush()?; // 判定より先に flush する
    if let Verdict::Fail { level, count } = verdict {
        eprintln!("logsum: {} 以上の記録が {count} 件あります", level.label());
    }
    Ok(ExitCode::from(verdict.exit_code()))
}
```

`flush` を判定より前に置いているのは、標準出力のバッファに残った内容が、標準エラーのメッセージより後に出ないようにするためです。CIのログでは標準出力と標準エラーが混ざって表示されるので、結果の後に理由が出る順にしておきます。

`count_at_least` でよくある誤りは、`>=` ではなく `==` で比べることです。`--fail-on warn` で ERROR が数えられなくなります。テスト `higher_levels_also_count` がこれを見つけます。

`main` でよくある誤りは、`std::process::exit(verdict.exit_code() as i32)` と書くことです。結果は同じに見えますが、`out` のロックが `Drop` されないまま終わります。今回は直前で `flush` しているので出力は失われませんが、`main` に後始末を足したときに、その後始末が実行されなくなります。

```sh
cargo run --locked --manifest-path lectures/11-ai-specification-and-delegation/examples/demo/Cargo.toml -- shared/data/sample.log --fail-on error; echo "exit=$?"
cargo run --locked --manifest-path lectures/11-ai-specification-and-delegation/examples/demo/Cargo.toml --bin exit_codes
```

一つ目の出力は次のとおりです。標準エラーの行は、端末では標準出力の後に表示されます。

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
logsum: ERROR 以上の記録が 1 件あります
exit=3
```

動作例の [exit_codes](../examples/demo/src/bin/exit_codes.rs) は、`gate::judge` に五つの入力を渡し、判定と終了コードを表にします。

## 13. テストは何を確かめているか

凍結した契約 [requirements.rs](../solutions/reference/tests/requirements.rs) の十件は、第7節の表のとおり受け入れ条件と一対一に対応しています。ここでは、各テストが見つけたい誤実装を示します。

| テスト | 見つけたい誤実装 |
| --- | --- |
| `without_fail_on_errors_still_exit_0` | `--fail-on` がなくても ERROR で3を返す |
| `fail_on_error_exits_3_after_full_report` | 判定してすぐ終了し、結果を出力しない |
| `threshold_not_reached_exits_0` | 基準に届かなくても3を返す |
| `higher_levels_also_count` | `==` で比べ、上のレベルを数えない |
| `parse_failure_wins_over_fail_on` | 読めたところまでで判定して3を返す |
| `unknown_level_is_usage_error` | レベルを文字列で受け取り、実行時の失敗（1）にする |
| `skipped_lines_never_count` | 読み飛ばした行を ERROR 相当として数える |
| `any_file_can_trigger` | 最後のファイルだけで判定する |
| `every_load_path_agrees` | 一部の経路（非同期など）で判定を忘れる |
| `json_output_is_unchanged` | JSON に判定の結果を足し、機械が読む形式を変える |

`starter` の初期状態では、十件のうち三件（`without_fail_on_errors_still_exit_0`、`parse_failure_wins_over_fail_on`、`unknown_level_is_usage_error`）がすでに成功します。この三件は既存の契約を守るためのテストで、`judge` の「指定がなければ `Pass`」の部分と clap の宣言は配布済みだからです。成功している三件を「実装が進んだ」と数えないように注意します。三件は、実装の途中で既存の振る舞いを壊したときに失敗するためにあります。

完成例には、凍結した契約のほかに、`gate.rs` の単体テストが三件あります。こちらは完成例の内部の設計（`Verdict` と `judge`）を守るテストで、契約ではありません。自分の実装で別の設計を選んだなら、単体テストも自分の設計に合わせて書きます。

## 14. 演習と事後課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。演習は四つの段階で進めます。

1. 総合レビューの改善候補を Manifest に書き直す。題材は `--fail-on` だが、自分の改善候補で書いてもよい。
2. ADR を書き、代替案を二つ以上比べる。
3. AIへの依頼文を書く（第9節の五つの役割を含める）。AIを使わない場合は、依頼文を書いたうえで自分で実装する。
4. `src/gate.rs` を実装し、凍結した契約を通す。

`starter` の初期状態では、`cargo check` は成功し、`cargo test --test requirements` は3件成功・3件失敗・4件保留になります。失敗は未実装の `todo!` によるものです。

```sh
cd lectures/11-ai-specification-and-delegation/exercises/starter
cargo test --locked --test requirements higher_levels_also_count
```

AIを使った場合は、提案を採用する前に第11節の五つの手順を通し、どの手順で何を見つけたかを提出メモに書きます。AIを使わなかった場合も、同じ手順を自分の差分に当てます。

診断例は三つです。どれも、委任したコードを受け取ったときにコンパイラが先に止めてくれる誤りです。

一つ目の [rejected.rs](../examples/diagnostics/rejected.rs) は、判定を終了コードに変える `match` が `Verdict::Fail` を扱っていないため E0004 になります。AIに委任したコードでも、enum のすべての値を扱う義務はコンパイラが検査します。`_ =>` でまとめれば通りますが、`Verdict` に variant を足したときの検出が失われます。

二つ目の [exit_code_type.rs](../examples/diagnostics/exit_code_type.rs) は、契約の「終了コード3」を整数のまま返そうとする例です。

```rust,compile_fail,E0308
use std::process::ExitCode;

fn main() -> ExitCode {
    let failed = true;
    if failed {
        return 3;
    }
    ExitCode::SUCCESS
}
```

```text
error[E0308]: mismatched types
 --> examples/diagnostics/exit_code_type.rs:9:16
  |
6 | fn main() -> ExitCode {
  |              -------- expected `ExitCode` because of return type
...
9 |         return 3;
  |                ^ expected `ExitCode`, found integer
```

`main` の戻り値の型は `ExitCode` なので、`3` は返せません。`ExitCode::from(3)` と書けば通ります。診断の `help:` は `3.into()` を示します。これが通るのは、`ExitCode` が `From<u8>` を実装しているからです。ただし型が保証するのは「終了コードである」ことまでです。「3 は閾値を超えたという意味」という約束は、ADR-0001 と受け入れテストで固定します。

三つ目の [renamed_api.rs](../examples/diagnostics/renamed_api.rs) は、委任先が関数名を `count_at_least` から `count_above_or_equal` に「改善」した例です。

```text
error[E0425]: cannot find function `count_at_least` in this scope
  --> examples/diagnostics/renamed_api.rs:17:16
   |
17 |     assert_eq!(count_at_least(&levels, Level::Error), 1);
   |                ^^^^^^^^^^^^^^ not found in this scope
```

凍結した受け入れテストは、公開APIの名前で関数を呼びます。そのため名前を変えると、テストはコンパイルの段階で止まります。直すのはテストではなく実装の方で、契約の名前に戻します。名前を本当に変えたいなら、第13回で扱うように ADR で契約を改訂します。よくある誤解は、テストが通らないならテストの呼び出しを新しい名前に合わせればよいと思い込むことです。凍結契約のテストを書き換えると、何を約束していたのかが失われます。

事後課題は、保留の四件を通すことと、自分の Manifest・ADR・依頼文を提出することです。詳細は [事後課題](../assignments/homework.md) にあります。

## 15. まとめと次回

今回の要点は三つです。

- AIに渡す前に、Manifest（問題・非目標・受け入れ条件）と ADR（決定・捨てた案）を書く。守るべき既存の契約も受け入れ条件に含める。
- 受け入れテストは実装から独立して、外から観察できる振る舞いで書き、sha256 で凍結する。改訂するときは理由を要求の側に求め、記録を残す。
- 依頼文には、目的・守るもの・判断済みのこと・合格の基準・触ってよい範囲を入れ、確かめていないことの一覧を返してもらう。

今回扱わなかったものもあります。AIの出力の品質を測る方法、モデルの違いによる比較、AIを組み込んだプログラムの作り方は、この講座の範囲外です。

次回は検証とデバッグです。凍結した契約はそのままに、三つのAIの提案と、不具合を含んだ実装を受け取ります。テストが落ちたときに入力を小さくして原因を絞り込む方法と、テストが通っても残る問題を差分から見つける方法を扱います。

## 一次資料

- [The Rust Programming Language 11.3 Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)：統合テストの置き場所と、バイナリのテストの考え方。
- [The Cargo Book: Environment variables（CARGO_BIN_EXE_<name>）](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates)：統合テストからバイナリを起動するための変数。
- [std::process::ExitCode](https://doc.rust-lang.org/std/process/struct.ExitCode.html) と [std::process::Termination](https://doc.rust-lang.org/std/process/trait.Termination.html)：`main` の戻り値と終了コード。
- [std::process::exit](https://doc.rust-lang.org/std/process/fn.exit.html)：デストラクタが実行されないことの説明。
- [Architecture Decision Records（adr.github.io）](https://adr.github.io/)：ADR の目的と書式の例。
- [The Cargo Book: cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)：`--ignored` と `--include-ignored` の違い。

## 添付標準との対応

この本文で使った MDES と T-RDE は、社内標準 [MDES マニフェストの参照コピー](../../../docs/standards/zyx-mdes-manifest.md) の3章（四相）、13章（Prototype First）、14章（Test First）、16章（T-RDE）、20章（ADR）に対応します。演習に必要な定義は本文の第2・3・6・8・10節に書いたので、標準を読まなくても進められます。この回の四相の扱いは [mdes.md](../mdes.md) にまとめてあります。教材が標準の手順をどこまで実際に運用したか（ブランチ、PR、CI）は、[全体監査](../../../docs/mdes-alignment-audit.md) で資料の有無と区別して記録しています。

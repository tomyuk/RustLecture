# 第9回 講義テキスト：並行処理と共有状態

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「複数の処理を同時に動かすとき、データをどう受け渡すか。」です。複数ファイルを独立したスレッドで解析し、入力順の結果をまとめる。共有カウンタとチャネル方式を比較する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 最終課題の進捗確認 |
| 15〜40分 | スレッド、所有権の移動、Send・Sync |
| 40〜65分 | チャネル、Arc・Mutex、Rcとの違い |
| 65〜105分 | 演習：複数ファイルの並行集計 |
| 105〜120分 | 終了処理、失敗、共有範囲のレビュー |

## 1. 並行実行できる処理と、最後に決めること

別ファイルの読み取りと解析は、それぞれの入力だけで実行できます。一方、利用者へ返す結果の順序と、失敗をどの順で報告するかは全体として決める必要があります。単にthread::spawnを付けるだけでは、その契約は決まりません。

本課題は小さなファイルを最大32個までとし、一ファイルにつき一スレッドを作る教材です。無制限のスレッド生成を実務の推奨設計とはしません。大量の入力を扱う場合には、上限付きのワーカープールなど、別の実行管理が必要です。

## 2. moveクロージャで、ワーカーへ値を渡す

thread::spawnへ渡すクロージャが、外側の短命なパスへの参照を持ったままだと、呼び出し元の終了後に参照先がなくなる問題があります。pathsの各PathBufを複製してクロージャへmoveし、ワーカーが自分の入力パスを保持できるようにします。

ここで複製するのはパスの表現であり、ファイル内容ではありません。また、moveという語が、CPU上で別のスレッドへ即座に処理を移す命令を表すわけでもありません。捕捉の所有関係と、スレッドを起動する操作を分けて読んでください。

![独立して処理し、入力順に結果をまとめる。入力パスの列：最大32個。各ワーカーがパスを所有。スレッドごとのResult：ファイル読取と解析は独立に進む。全ハンドルをjoin：入力順で統合し、失敗も返す](figures/worker-results.png)

図：独立して処理し、入力順に結果をまとめる。

## 3. joinで終了と結果を観測する

spawnはJoinHandleを返します。ハンドルを落とすだけでは、ワーカーを停止して終了待ちをしたことにはなりません。joinして、ワーカーの返した値と、パニックが起きなかったかを確認します。

本例ではワーカーがResult<Vec<Record>,LoadError>を返すため、joinの結果には外側のスレッド成功・失敗と、内側の入力成功・失敗があります。Ok(Ok(...))、Ok(Err(...))、Err(...)の三経路を区別します。どの層の失敗を扱っているかを指して説明してください。

## 4. 先に失敗しても、後のハンドルを捨てない

最初のワーカーが入力エラーを返したところで?を使って関数を終えると、残りのハンドルをjoinせずに捨てる可能性があります。処理自体は別スレッドで継続するので、呼び出し元が「終わった」と思う状態とずれます。

parallelは最初の失敗を覚えておき、すべてのjoinを済ませてからErrを返します。成功した一部のレコードは内部で集めても、最終的に失敗なら正常な全件結果として返しません。部分成功が必要なら、別の戻り値の契約を設計します。

![どこで合計を更新するかを比較する。Arc<Mutex<usize>>：各ワーカーが短いロックで加算。mpscチャネル：各ワーカーは件数を送信する。受信側：一箇所で合計。全送信者の終了も管理](figures/shared-or-channel.png)

図：どこで合計を更新するかを比較する。

## 5. 完了順と入力順は違う

ワーカーの完了順はOSのスケジューリングやファイルの大きさによって変わります。parallelはハンドルを入力順に保持し、その順にjoinしてレコードを追加するため、結果も入力ファイル順になります。早く終わった順が必要なら別の設計です。

入力順にjoinして待っても、先に作った他のワーカーは実行を進めています。joinを入力順にすることと、ファイル処理を最初から逐次実行することは同じではありません。テストは処理時間より、結果の内容と順序を確認します。

## 6. ArcとMutexは、違う責任を持つ

Arcは参照カウントによって所有を共有し、最後の所有者まで値を生存させます。Mutexは同時のアクセスを調整し、ロックを取得した間に中身を操作します。Arcだけで中の値を自由に変更できるわけではなく、Mutexだけで離れたスレッドへ所有権を共有できるとも限りません。

shared_countではArc<Mutex<usize>>を各ワーカーへ複製します。Arc::cloneは参照カウントを増やす操作で、カウンタ本体を別々に複製する意味ではありません。第2回のString::cloneとの違いを、ここで改めて確認します。

## 7. ロック範囲を、必要な更新へ絞る

ファイルを読む前からロックし、そのまま解析すると、他のワーカーはI/O待ちの間もカウンタへ近付けません。本例は読取・解析をロック外で済ませ、件数を加える短い範囲だけロックします。MutexGuardがスコープを出ると解放されます。

lockはResultを返し、別の利用者がロック中にパニックしたことをpoisonとして知らせる場合があります。教材では無条件にunwrapせず失敗として伝えます。データ競合を防いでも、複数ロックの取得順によるデッドロックや、更新条件の論理的な誤りまで消えるわけではありません。

## 8. チャネルとSend・Sync

channel_countは各ワーカーから件数または失敗を送ります。受信側だけが合計を更新するので、共有カウンタのロックは不要になります。送信側の元のtxをdropし、複製した送信者も全員終了すると、受信の反復が終わります。元の送信者を残すと、もう値が来ないのに待ち続ける原因になります。

Sendはスレッド間で値を渡せる性質、Syncは共有参照をスレッド間で使うための性質です。RcがSendではない診断例から、その型を使う文脈を確認します。「Arcに包めばどんな中身でも安全」とは言えず、中身にも必要な条件があります。

![エラーを見付けても、終了管理を続ける。一部のワーカーが失敗：最初の失敗を記録する。残りのハンドル：すべてjoinして終了を観測する。呼び出し元へ返す：Err。部分結果を成功とはしない](figures/drain-before-return.png)

図：エラーを見付けても、終了管理を続ける。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：所有する値をワーカーへ渡す

<!-- standalone -->
```rust
fn main() {
    let text = String::from("記録");
    let handle = std::thread::spawn(move || text.len());
    assert_eq!(handle.join().unwrap(), 6);
}
```

クロージャはtextを所有するので、短命な外側の参照に依存しません。joinは単なる待機ではなく、ワーカーの値またはパニックを受け取る入口でもあります。ここでは固定の小例なのでunwrapしていますが、本体の外部入力では失敗を分類して返します。

#### 確認例2：送信者が全員終わると受信が終わる

<!-- standalone -->
```rust
fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || tx.send(3).unwrap());
    let values: Vec<_> = rx.into_iter().collect();
    worker.join().unwrap();
    assert_eq!(values, [3]);
}
```

この例はtxそのものを一つのワーカーへ移しています。複数へcloneする本体では、元のtxも明示的にdropして受信終了の条件を満たします。送信者が生きたまま受信し続ける問題と、メッセージが一つ失敗する問題は別の原因として調べます。

#### 確認例3：Guardの範囲を短くする

<!-- standalone -->
```rust
fn main() {
    let total = std::sync::Mutex::new(0);
    let prepared = [1, 2, 3].len();
    { let mut guard = total.lock().unwrap(); *guard += prepared; }
    assert_eq!(*total.lock().unwrap(), 3);
}
```

準備した値を加える範囲だけGuardを保持しています。本体のファイル読取はこの範囲の外へ置きます。括弧の外へ出るとロックが解放されることを、二回目のlockへ進める点と対応させて読んでください。複数ロックの安全な順序までこの小例が証明しているわけではありません。

#### 確認例4：入力順にjoinしてもワーカーは動く

<!-- standalone -->
```rust
fn main() {
    let handles: Vec<_> = [3, 1, 2].into_iter().map(|n| std::thread::spawn(move || n * 2)).collect();
    let result: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(result, [6, 2, 4]);
}
```

作った後のハンドルを入力順に並べたため、結果もその順で集まります。完了がどの順だったかは、このassertからは分かりません。速度やスケジューリングの観測と、出力順の契約を分けます。失敗が起きる本体では、途中で早期に抜けて残りを捨てないことも必要です。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `parallel` | パスを所有するクロージャでワーカーを作り、全ハンドルを入力順にjoinする。エラーを覚えても残りのjoinを続け、失敗時には部分結果を正常結果として返さない。 |
| `shared_count` | ファイル読取と解析はロックの外で行い、件数の加算だけMutexGuardの範囲へ入れる。Arcは所有の共有、Mutexはアクセスの調整という役割を分ける。 |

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

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};
pub const MAX_FILES: usize = 32;
#[derive(Debug)]
pub enum BatchError {
    TooManyFiles,
    WorkerPanic,
    Load { index: usize, source: LoadError },
}
pub fn parallel(paths: &[PathBuf]) -> Result<Vec<Record>, BatchError> {
    if paths.len() > MAX_FILES {
        return Err(BatchError::TooManyFiles);
    }
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| thread::spawn(move || load_records(&path)))
        .collect();
    let mut records = Vec::new();
    let mut failure = None;
    for (index, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(mut part)) => records.append(&mut part),
            Ok(Err(source)) => {
                if failure.is_none() {
                    failure = Some(BatchError::Load { index, source });
                }
            }
            Err(_) => {
                if failure.is_none() {
                    failure = Some(BatchError::WorkerPanic);
                }
            }
        }
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(records),
    }
}
pub fn shared_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    let count = Arc::new(Mutex::new(0_usize));
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| {
            let count = Arc::clone(&count);
            thread::spawn(move || -> Result<(), String> {
                let records = load_records(&path).map_err(|e| e.to_string())?;
                let mut total = count.lock().map_err(|_| String::from("poisoned"))?;
                *total += records.len();
                Ok(())
            })
        })
        .collect();
    let mut failure = None;
    for handle in handles {
        match handle.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                failure.get_or_insert(e);
            }
            Err(_) => {
                failure.get_or_insert(String::from("worker panic"));
            }
        }
    }
    if let Some(error) = failure {
        return Err(error);
    }
    let total = *count.lock().map_err(|_| String::from("poisoned"))?;
    Ok(total)
}
pub fn channel_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    let (tx, rx) = mpsc::channel();
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| {
            let tx = tx.clone();
            thread::spawn(move || {
                let result = load_records(&path)
                    .map(|r| r.len())
                    .map_err(|e| e.to_string());
                let _ = tx.send(result);
            })
        })
        .collect();
    drop(tx);
    let mut total = 0;
    let mut failure = None;
    for result in rx {
        match result {
            Ok(n) => total += n,
            Err(e) => {
                failure.get_or_insert(e);
            }
        }
    }
    for handle in handles {
        if handle.join().is_err() {
            failure.get_or_insert(String::from("worker panic"));
        }
    }
    failure.map_or(Ok(total), Err)
}
```

### 実装を追う順序

#### parallel

パスを所有するクロージャでワーカーを作り、全ハンドルを入力順にjoinする。エラーを覚えても残りのjoinを続け、失敗時には部分結果を正常結果として返さない。

#### shared_count

ファイル読取と解析はロックの外で行い、件数の加算だけMutexGuardの範囲へ入れる。Arcは所有の共有、Mutexはアクセスの調整という役割を分ける。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture09_reference::*;
fn main() -> std::process::ExitCode {
    let paths: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    match parallel(&paths) {
        Ok(records) => {
            println!("records={}", records.len());
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error:?}");
            std::process::ExitCode::from(1)
        }
    }
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml
```

第9回はパスなしなら入力0個としてrecords=0です。複数ファイルを処理する操作はハンズオンへ記載しています。

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `empty_batch` | 入力ファイル0個 | 授業内 |
| `all_records` | 全ファイルの件数 | 授業内 |
| `input_order` | 入力順で結果を統合 | 授業内 |
| `missing_input` | 不在ファイルの位置 | 授業内 |
| `invalid_input` | 不正ファイルの位置 | 授業内 |
| `bounded_workers` | 33ファイルは拒否 | 授業内 |
| `shared_success` | 共有カウンタの件数 | 事後課題 |
| `same_as_channel` | チャネルとの一致 | 事後課題 |
| `shared_failure` | 共有方式の入力失敗 | 事後課題 |
| `shared_empty` | 共有方式の空入力 | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture09_reference::*;

fn files(dir: &TempDir) -> Vec<std::path::PathBuf> {
    let a = dir.0.join("a");
    let b = dir.0.join("b");
    std::fs::write(&a, "INFO|起動\n").unwrap();
    std::fs::write(&b, "WARN|注意\nERROR|失敗\n").unwrap();
    vec![a, b]
}
#[test]
fn empty_batch() {
    assert!(parallel(&[]).unwrap().is_empty());
}
#[test]
fn all_records() {
    let dir = TempDir::new();
    assert_eq!(parallel(&files(&dir)).unwrap().len(), 3);
}
#[test]
fn input_order() {
    let dir = TempDir::new();
    let records = parallel(&files(&dir)).unwrap();
    assert_eq!(records[0].message, "起動");
    assert_eq!(records[2].message, "失敗");
}
#[test]
fn missing_input() {
    let dir = TempDir::new();
    assert!(matches!(
        parallel(&[dir.0.join("missing")]),
        Err(BatchError::Load { index: 0, .. })
    ));
}
#[test]
fn invalid_input() {
    let dir = TempDir::new();
    let mut paths = files(&dir);
    let bad = dir.0.join("bad");
    std::fs::write(&bad, "BAD|x").unwrap();
    paths.push(bad);
    assert!(matches!(
        parallel(&paths),
        Err(BatchError::Load { index: 2, .. })
    ));
}
#[test]
fn bounded_workers() {
    assert!(matches!(
        parallel(&vec![std::path::PathBuf::from("x"); 33]),
        Err(BatchError::TooManyFiles)
    ));
}
#[test]
fn shared_success() {
    let dir = TempDir::new();
    assert_eq!(shared_count(&files(&dir)).unwrap(), 3);
}
#[test]
fn same_as_channel() {
    let dir = TempDir::new();
    let paths = files(&dir);
    assert_eq!(shared_count(&paths), channel_count(&paths));
}
#[test]
fn shared_failure() {
    let dir = TempDir::new();
    assert!(shared_count(&[dir.0.join("missing")]).is_err());
}
#[test]
fn shared_empty() {
    assert_eq!(shared_count(&[]).unwrap(), 0);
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
use std::{rc::Rc,thread};fn main(){let n=Rc::new(1);thread::spawn(move||println!("{n}"));}
```

期待する診断はE0277です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第9回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：shared_countを実装し、成功、チャネルとの一致、ファイル不在、空入力を確認する。部分的に失敗したときでも、作ったスレッドをすべてjoinしてから返す理由を説明する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：最大32ファイル、ファイル全体読取。一スレッドずつの生成に失敗するOS資源枯渇は独自エラーへ変換していない。パニック経路の故障注入や性能比較は未実施。

次へつながる問いは「非同期処理と総合レビューを扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch16-00-concurrency.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。

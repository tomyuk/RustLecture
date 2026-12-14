//! 待ち時間のある読み込みを、非同期にまとめて扱う。
//!
//! 読み込み元は `Fetch` trait で抽象化する。本番はファイル（`FileFetch`）、テストは
//! 決まった時間だけ待ってから本文を返す偽物（`FakeFetch`）を使う。
//! テストでは Tokio の時間を止めて進めるので、実際に待たずにタイムアウトを試せる。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use thiserror::Error;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, sleep_until, timeout};

use crate::error::ParseError;
use crate::parse::{Parsed, Policy, parse_text};

/// 非同期の読み込みの失敗。
#[derive(Debug, Error)]
pub enum FetchError {
    /// 読み込み元が見つからない、または読めない。
    #[error("{name} を読めません")]
    Io {
        /// 読み込み元の名前。
        name: String,
        /// 元のエラー。
        #[source]
        source: std::io::Error,
    },
    /// 上限時間内に終わらなかった。
    #[error("{name} が {limit:?} 以内に終わりませんでした")]
    TimedOut {
        /// 読み込み元の名前。
        name: String,
        /// 上限時間。
        limit: Duration,
    },
    /// 内容が不正だった。
    #[error("{name}: {source}")]
    Parse {
        /// 読み込み元の名前。
        name: String,
        /// 元のエラー。
        #[source]
        source: ParseError,
    },
}

/// 名前を受け取って本文を返す、非同期の読み込み元。
///
/// `async fn fetch(&self, ...)` と書くこともできるが、公開 trait では戻り値の Future が
/// `Send` かどうかを利用側が指定できない（`async_fn_in_trait` lint が警告する）。
/// `tokio::spawn` で別スレッドに渡すには `Send` が要るので、ここでは `impl Future + Send` と明記する。
pub trait Fetch {
    /// 本文を読む。
    fn fetch(&self, name: &str) -> impl Future<Output = std::io::Result<String>> + Send;
}

/// ファイルシステムから読む。`name` をパスとして扱う。
#[derive(Debug, Clone, Copy, Default)]
pub struct FileFetch;

impl Fetch for FileFetch {
    fn fetch(&self, name: &str) -> impl Future<Output = std::io::Result<String>> + Send {
        // name は借用なので、Future に持たせる前に所有する String にする。
        let path = name.to_string();
        async move { tokio::fs::read_to_string(path).await }
    }
}

/// テスト用の読み込み元。名前ごとに「待ち時間」と「本文」を決めておく。
#[derive(Debug, Clone, Default)]
pub struct FakeFetch {
    pages: HashMap<String, (Duration, String)>,
}

impl FakeFetch {
    /// 読み込み元を一つ足す。
    pub fn with(mut self, name: &str, delay: Duration, text: &str) -> Self {
        self.pages
            .insert(name.to_string(), (delay, text.to_string()));
        self
    }
}

impl Fetch for FakeFetch {
    fn fetch(&self, name: &str) -> impl Future<Output = std::io::Result<String>> + Send {
        // 見つかった内容を複製して Future に移す。Future が self を借り続けないようにするため。
        let page = self.pages.get(name).cloned();
        async move {
            let (delay, text) =
                page.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
            sleep(delay).await;
            Ok(text)
        }
    }
}

/// 一つの名前を読み、上限時間付きで解析する。
async fn fetch_one<F: Fetch>(
    fetcher: &F,
    name: String,
    limit: Duration,
    policy: Policy,
) -> Result<Parsed, FetchError> {
    // timeout は「上限内に終われば Ok(中身)、超えたら Err(Elapsed)」を返す。超えた Future は drop される。
    let text = match timeout(limit, fetcher.fetch(&name)).await {
        Ok(Ok(text)) => text,
        Ok(Err(source)) => return Err(FetchError::Io { name, source }),
        Err(_) => return Err(FetchError::TimedOut { name, limit }),
    };
    parse_text(&text, policy).map_err(|source| FetchError::Parse { name, source })
}

/// すべての名前を同時に読み、入力と同じ順で結果を返す。
///
/// `tokio::spawn`（ここでは `JoinSet::spawn`）に渡すタスクは `Send + 'static` でなければならない。
/// タスクはどのスレッドで、いつまで動くか分からないので、呼び出し元の変数を借りられない。
/// そのため `names` は `Vec<String>` で所有権ごと受け取り、`fetcher` は `Arc` で共有する。
pub async fn fetch_all<F>(
    fetcher: F,
    names: Vec<String>,
    limit: Duration,
    policy: Policy,
) -> Vec<Result<Parsed, FetchError>>
where
    F: Fetch + Send + Sync + 'static,
{
    let fetcher = Arc::new(fetcher);
    let mut set = JoinSet::new();
    for (index, name) in names.into_iter().enumerate() {
        let fetcher = Arc::clone(&fetcher);
        set.spawn(async move { (index, fetch_one(&*fetcher, name, limit, policy).await) });
    }
    // join_next は終わった順に返す。index で入力の順に並べ直す。
    let mut results: Vec<_> = set.join_all().await;
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// 締め切りまでに終わったものだけを集める。
#[derive(Debug, Default)]
pub struct Partial {
    /// 締め切りまでに終わった名前と結果（入力の順）。
    pub done: Vec<(String, Result<Parsed, FetchError>)>,
    /// 締め切りに間に合わなかった名前（入力の順）。
    pub pending: Vec<String>,
}

/// 全体の締め切り `deadline` までに終わった結果を返し、残りは中止する。
///
/// `tokio::select!` は複数の Future を同時に待ち、最初に完了した枝だけを実行する。
/// 選ばれなかった枝の Future は drop される。ここでは「次のタスクの完了」と「締め切り」を競わせる。
pub async fn fetch_until<F>(
    fetcher: F,
    names: Vec<String>,
    deadline: Duration,
    policy: Policy,
) -> Partial
where
    F: Fetch + Send + Sync + 'static,
{
    let fetcher = Arc::new(fetcher);
    let until = Instant::now() + deadline;
    let mut set = JoinSet::new();
    for (index, name) in names.iter().cloned().enumerate() {
        let fetcher = Arc::clone(&fetcher);
        // 個々のタスクの上限は全体の締め切りと同じにしておく。
        set.spawn(async move {
            (
                index,
                name.clone(),
                fetch_one(&*fetcher, name, deadline, policy).await,
            )
        });
    }
    let mut finished = Vec::new();
    loop {
        tokio::select! {
            next = set.join_next() => match next {
                Some(Ok(item)) => finished.push(item),
                // タスクが panic した場合。ここでは呼び出し元へ伝える。
                Some(Err(error)) => std::panic::resume_unwind(error.into_panic()),
                None => break,
            },
            _ = sleep_until(until) => break,
        }
    }
    // set を drop すると、まだ動いているタスクは中止（abort）される。
    drop(set);
    finished.sort_by_key(|(index, _, _)| *index);
    let done_names: Vec<String> = finished.iter().map(|(_, name, _)| name.clone()).collect();
    Partial {
        pending: names
            .into_iter()
            .filter(|name| !done_names.contains(name))
            .collect(),
        done: finished
            .into_iter()
            .map(|(_, name, result)| (name, result))
            .collect(),
    }
}

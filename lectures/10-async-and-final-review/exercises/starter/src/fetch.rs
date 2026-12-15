//! 待ち時間のある読み込みを、非同期にまとめて扱う。
//!
//! 読み込み元は `Fetch` trait で抽象化する。本番はファイル（`FileFetch`）、テストは
//! 決まった時間だけ待ってから本文を返す偽物（`FakeFetch`）を使う。
//! テストでは Tokio の時間を止めて進めるので、実際に待たずにタイムアウトを試せる。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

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
    todo!("第10回: fetch_one を実装する")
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
    todo!("第10回: fetch_all を実装する")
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
    todo!("第10回: fetch_until を実装する")
}

//! 複数ファイルを並行して読む。
//!
//! 同じ処理を二通りに書く。どちらも結果を入力と同じ順で返し、失敗があれば入力順で最初の失敗を返す。
//! 並行に動かしても、出力が実行のたびに変わらないようにするため。

use std::path::PathBuf;
use std::thread;

use rayon::prelude::*;

use crate::error::LoadError;
use crate::parse::{Parsed, Policy, load};

/// ファイルごとにスレッドを立てて読む。
///
/// `thread::scope` の中で立てたスレッドは、scope を抜ける前に必ず join される。
/// そのため、スレッドに `paths` の要素を `move` せず、借用のまま渡せる（`'static` が要らない）。
pub fn load_scoped(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    thread::scope(|scope| {
        // 先に全スレッドを立ててから join する。立てるたびに join すると順次実行と変わらない。
        let handles: Vec<_> = paths
            .iter()
            .map(|path| scope.spawn(move || load(path, policy)))
            .collect();
        handles
            .into_iter()
            // join の Err はスレッドが panic したことを表す。panic は呼び出し元へそのまま伝える。
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

/// `rayon` のスレッドプールで読む。
///
/// `iter` を `par_iter` に変えるだけで、要素の処理がプールのスレッドに分配される。
/// `collect` は並行に動いても入力の順を保つ。
pub fn load_rayon(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    paths.par_iter().map(|path| load(path, policy)).collect()
}

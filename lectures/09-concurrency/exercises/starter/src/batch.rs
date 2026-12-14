//! 複数ファイルを並行して読む。
//!
//! 同じ処理を二通りに書く。どちらも結果を入力と同じ順で返し、失敗があれば入力順で最初の失敗を返す。
//! 並行に動かしても、出力が実行のたびに変わらないようにするため。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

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
    todo!("第9回: load_scoped を実装する")
}

/// `rayon` のスレッドプールで読む。
///
/// `iter` を `par_iter` に変えるだけで、要素の処理がプールのスレッドに分配される。
/// `collect` は並行に動いても入力の順を保つ。
pub fn load_rayon(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    todo!("第9回: load_rayon を実装する")
}

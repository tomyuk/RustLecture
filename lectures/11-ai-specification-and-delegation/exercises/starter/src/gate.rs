//! `--fail-on` の判定。集計とは別に、「この結果でCIを止めるか」を決める。
//!
//! 判定は出力の後に行い、終了コードだけに反映する。標準出力の内容は `--fail-on` の有無で変えない。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

use crate::model::{Level, Record};
use crate::parse::Parsed;

/// 判定の結果。`main` はこれを終了コードに変える。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// 止める理由がない。`--fail-on` を指定しなかった場合もこれ。
    Pass,
    /// `level` 以上の記録が `count` 件あった。`count` は1以上。
    Fail {
        /// `--fail-on` で指定したレベル。
        level: Level,
        /// そのレベル以上の記録の件数。
        count: usize,
    },
}

impl Verdict {
    /// プロセスの終了コード。0は成功、3は「処理は成功したが基準を超えた」。
    ///
    /// 1（入力・出力の失敗）と2（使い方の誤り）とは別の値にして、CIが理由を区別できるようにする。
    pub fn exit_code(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Fail { .. } => 3,
        }
    }
}

/// `minimum` 以上の重要度を持つ記録の件数。
///
/// 数えるのは受け付けた記録（`Record`）だけ。`--skip` で読み飛ばした行は、
/// 本文に `ERROR` と書いてあってもレベルが確定していないので数えない。
pub fn count_at_least(records: &[Record], minimum: Level) -> usize {
    todo!("第11回: count_at_least を実装する")
}

/// 読み込み結果と `--fail-on` の指定から判定する。指定がなければ常に `Pass`。
pub fn judge(parsed: &Parsed, fail_on: Option<Level>) -> Verdict {
    // --fail-on を指定しなければ常に Pass。既存の利用者の終了コードを変えないため、ここは配布済み。
    let Some(level) = fail_on else {
        return Verdict::Pass;
    };
    todo!("第11回: {level:?} 以上の記録を数えて判定する")
}

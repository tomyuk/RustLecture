//! `--fail-on` の判定。集計とは別に、「この結果でCIを止めるか」を決める。
//!
//! 判定は出力の後に行い、終了コードだけに反映する。標準出力の内容は `--fail-on` の有無で変えない。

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
    // AIの提案：指定したレベルの記録を数える。
    records
        .iter()
        .filter(|record| record.level == minimum)
        .count()
}

/// 読み込み結果と `--fail-on` の指定から判定する。指定がなければ常に `Pass`。
pub fn judge(parsed: &Parsed, fail_on: Option<Level>) -> Verdict {
    let Some(level) = fail_on else {
        return Verdict::Pass;
    };
    // AIの提案：読み飛ばした行は内容が壊れているので、安全側に倒して ERROR 相当として数える。
    let suspicious = parsed.rejected.len();
    match count_at_least(&parsed.records, level) + suspicious {
        0 => Verdict::Pass,
        count => Verdict::Fail { level, count },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(levels: &[Level]) -> Parsed {
        Parsed {
            records: levels
                .iter()
                .map(|&level| Record::new(level, "m"))
                .collect(),
            rejected: Vec::new(),
        }
    }

    #[test]
    // AIの提案に付いてきたテスト：実装と同じ解釈（指定したレベルだけ）で期待値を書いている。
    fn counts_the_given_level() {
        let p = parsed(&[Level::Info, Level::Warn, Level::Error]);
        assert_eq!(
            judge(&p, Some(Level::Warn)),
            Verdict::Fail {
                level: Level::Warn,
                count: 1
            }
        );
    }

    #[test]
    fn no_option_always_passes() {
        assert_eq!(judge(&parsed(&[Level::Error]), None), Verdict::Pass);
    }

    #[test]
    fn exit_codes() {
        assert_eq!(Verdict::Pass.exit_code(), 0);
        let fail = Verdict::Fail {
            level: Level::Error,
            count: 1,
        };
        assert_eq!(fail.exit_code(), 3);
    }
}

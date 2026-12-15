//! 記録の絞り込みと数え上げ。どの関数も入力を借りるだけで、所有権を取らない。

use std::collections::HashMap;
use std::hash::Hash;

use crate::model::{Level, Record};

/// `minimum` 以上のレベルの記録を、元の順で返すイテレータ。
///
/// 戻り値の型を `impl Iterator` と書くと、具体的な型（`Filter<Iter<Record>, クロージャ>`）を
/// 呼び出し元に見せずに済む。要素は `&Record` で、`records` を借りている間だけ使える。
/// `+ '_` は「このイテレータは引数の借用を含む」ことを示す。
pub fn at_least(records: &[Record], minimum: Level) -> impl Iterator<Item = &Record> + '_ {
    // minimum は Copy なので、move でクロージャに値を持たせる。records の借用とは独立している。
    records.iter().filter(move |record| record.level >= minimum)
}

/// `key` が返す値ごとに件数を数える。
///
/// `key` は `Fn(&Record) -> K` で、何度呼んでも外の状態を書き換えない関数を受け取る。
/// レベル別にも、メッセージの長さ別にも、同じ関数で数えられる。
///
/// `'a` を `records` と `key` の引数の両方に書くのは、`key` が借用を返せるようにするため。
/// `F: Fn(&Record) -> K` と書くと「どんな短い借用でも受け取れる関数」になり、
/// `|r| r.message.as_str()` のように引数から借りた `&str` を返すクロージャが渡せなくなる。
pub fn count_by<'a, K, F>(records: &'a [Record], key: F) -> HashMap<K, usize>
where
    K: Eq + Hash,
    F: Fn(&'a Record) -> K,
{
    let mut counts = HashMap::new();
    for record in records {
        // entry API は「なければ0を入れてから足す」を一回の検索で行う。
        *counts.entry(key(record)).or_insert(0) += 1;
    }
    counts
}

/// 出現回数の多いメッセージを上位 `n` 件返す。同じ回数ならメッセージの辞書順。
///
/// 返す `&str` は `records` の中の `String` を借りている。
pub fn top_messages(records: &[Record], n: usize) -> Vec<(&str, usize)> {
    let counts = count_by(records, |record| record.message.as_str());
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    // HashMap の順は決まっていないので、並べ替えの規則を必ず決めておく。
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranked.truncate(n);
    ranked
}

/// メッセージ中の `word` を `***` に置き換える。記録はその場で書き換える。
///
/// `iter_mut` は `&mut Record` を一つずつ貸し出す。同時に二つの要素を書き換えることはない。
/// 戻り値は書き換えた件数。
pub fn redact(records: &mut [Record], word: &str) -> usize {
    if word.is_empty() {
        return 0;
    }
    let mut changed = 0;
    records
        .iter_mut()
        .filter(|record| record.message.contains(word))
        .for_each(|record| {
            // このクロージャは外の changed を書き換えるので FnMut になる。
            record.message = record.message.replace(word, "***");
            changed += 1;
        });
    changed
}

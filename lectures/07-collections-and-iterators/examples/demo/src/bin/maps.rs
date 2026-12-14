//! 第9節：HashMap・BTreeMap・HashSet の使い分け。
use lecture07_demo::*;
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let records = vec![
        Record::new(Level::Error, "disk".into()),
        Record::new(Level::Info, "boot".into()),
        Record::new(Level::Error, "net".into()),
        Record::new(Level::Warn, "disk".into()),
    ];

    // HashMap：キーで探すのが速い。反復の順序は決まっていない。
    let mut by_level: HashMap<Level, Vec<&str>> = HashMap::new();
    for r in &records {
        // or_default は Vec::new() を入れる。entry を使えば探すのは一度だけ。
        by_level.entry(r.level).or_default().push(&r.message);
    }
    println!("errors={:?}", by_level.get(&Level::Error));

    // BTreeMap：キーの順に並ぶ。表示や比較の結果を毎回同じにしたいときに使う。
    let sorted: BTreeMap<Level, usize> = by_level.iter().map(|(k, v)| (*k, v.len())).collect();
    println!("{sorted:?}");

    // HashSet：重複を除く。insert は新しく入ったときだけ true を返す。
    let mut topics = HashSet::new();
    let first_seen: Vec<&str> = records
        .iter()
        .map(|r| r.message.as_str())
        .filter(|m| topics.insert(*m))
        .collect();
    println!("first_seen={first_seen:?}");
}

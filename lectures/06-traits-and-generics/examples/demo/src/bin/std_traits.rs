//! 第8節：標準 trait を実装すると、標準の書き方が使えるようになる。
use lecture06_demo::*;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

// Level は Ord を derive しているので、BTreeMap のキーにでき、宣言順に並ぶ。
fn count_by_level(records: &[Record]) -> BTreeMap<Level, usize> {
    let mut counts = BTreeMap::new();
    for record in records {
        *counts.entry(record.level).or_insert(0) += 1;
    }
    counts
}

// 自分の型 Tag に標準 trait を実装する（孤児規則に反しない）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Tag(String);

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

// From を実装すると、"disk".into() で Tag が作れる。
impl From<&str> for Tag {
    fn from(value: &str) -> Self {
        Tag(value.to_lowercase())
    }
}

// FromStr を実装すると、str::parse::<Tag>() が使える。失敗の型も自分で選ぶ。
impl FromStr for Tag {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err("空のタグ".to_string())
        } else {
            Ok(Tag::from(s))
        }
    }
}

fn main() {
    let records = vec![
        Record::new(Level::Error, "a".into()),
        Record::new(Level::Info, "b".into()),
        Record::new(Level::Error, "c".into()),
    ];
    // Debug の {:?} は BTreeMap にもそのまま使える（要素が Debug なら）。
    println!("{:?}", count_by_level(&records));

    let tag: Tag = "DISK".into();
    println!("{tag}");
    println!("{:?}", "".parse::<Tag>());
    println!("{:?}", Tag::default());
}

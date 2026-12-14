//! 第3節：derive で何が使えるようになるか。
use logsum::model::*;
use std::collections::{BTreeSet, HashSet};

fn main() {
    let a = Record {
        level: Level::Warn,
        message: "注意".into(),
    };

    // Clone：明示的な複製。String の中身も複製される。
    let b = a.clone();
    // PartialEq：フィールドを順に比べる。
    println!("a == b: {}", a == b);
    // Debug：構造がそのまま見える表示。{:#?} は改行付き。
    println!("{a:?}");
    println!("{b:#?}");

    // Copy：Level は代入しても元が使える。
    let level = a.level;
    println!("{level:?} / 元も使える: {:?}", a.level);

    // Hash + Eq：HashSet に入れられる。Ord：BTreeSet で宣言順に並ぶ。
    let levels = [Level::Error, Level::Info, Level::Error];
    let unique: HashSet<Level> = levels.iter().copied().collect();
    let ordered: BTreeSet<Level> = levels.iter().copied().collect();
    println!("unique={} ordered={ordered:?}", unique.len());
    println!("Info < Error: {}", Level::Info < Level::Error);
}

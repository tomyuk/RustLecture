use lecture07_reference::*;

fn main() {
    let records = vec![
        Record::new(Level::Warn, "注意".into()),
        Record::new(Level::Info, "起動".into()),
    ];
    // count_iter は &[Record] を借りるだけ。records はこの後も使える。
    let counts = count_iter(&records);
    // HashMap の反復順は実行ごとに変わりうる。表示順は配列で固定する。
    for level in [Level::Info, Level::Warn, Level::Error] {
        // get は Option<&usize>。copied() で Option<usize> にし、なければ 0。
        println!("{level:?}={}", counts.get(&level).copied().unwrap_or(0));
    }
}

//! 第6節：Cargo.toml の依存の書き方（^、~、=）が、どの版を許すかを確かめる。
//! Cargo の実装を簡略化した写しで、プレリリース版などは扱わない。

/// 版番号（major.minor.patch）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u64, u64, u64);

fn parse(text: &str) -> Version {
    let mut parts = text.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    Version(
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// 要求を満たす版の範囲 [low, high) を返す。
fn range(requirement: &str) -> (Version, Version) {
    if let Some(v) = requirement.strip_prefix('=') {
        let v = parse(v);
        return (v, Version(v.0, v.1, v.2 + 1));
    }
    if let Some(v) = requirement.strip_prefix('~') {
        let v = parse(v);
        return (v, Version(v.0, v.1 + 1, 0)); // minor が同じ範囲
    }
    // ^ と、何も付けない書き方は同じ意味（Cargo の既定）。
    let v = parse(requirement.trim_start_matches('^'));
    let high = if v.0 > 0 {
        Version(v.0 + 1, 0, 0) // 1.x.y：major が同じなら互換
    } else if v.1 > 0 {
        Version(0, v.1 + 1, 0) // 0.x.y（x>0）：minor が同じなら互換
    } else {
        Version(0, 0, v.2 + 1) // 0.0.z：その版だけ
    };
    (v, high)
}

fn main() {
    let candidates = ["1.2.3", "1.2.9", "1.3.0", "2.0.0", "0.4.1", "0.5.0"];
    for req in ["1.2.3", "~1.2.3", "=1.2.3", "0.4.0"] {
        let (low, high) = range(req);
        let ok: Vec<&str> = candidates
            .iter()
            .copied()
            .filter(|c| {
                let v = parse(c);
                low <= v && v < high
            })
            .collect();
        println!("{req:>8} -> {ok:?}");
    }
}

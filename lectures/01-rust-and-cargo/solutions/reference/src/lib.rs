/// 1000要素以下のi32を前提に、件数・合計・最大値を返す。
pub fn summarize(values: &[i32]) -> (usize, i64, Option<i32>) {
    let mut count = 0;
    let mut total = 0_i64;
    let mut maximum = None;
    for value in values {
        // value は要素への参照（&i32）。* で参照の先の整数を読み、i32 として使う
        let value = *value;
        count += 1;
        total += i64::from(value);
        maximum = match maximum {
            None => Some(value),
            Some(current) => {
                if current > value {
                    Some(current)
                } else {
                    Some(value)
                }
            }
        };
    }
    (count, total, maximum)
}

/// 1000要素以下のi32のうち、0以上だけを集計する。
pub fn summarize_nonnegative(values: &[i32]) -> (usize, i64, Option<i32>) {
    let mut count = 0;
    let mut total = 0_i64;
    let mut maximum = None;
    for value in values {
        // value は要素への参照（&i32）。* で参照の先の整数を読み、i32 として使う
        let value = *value;
        if value < 0 {
            continue;
        }
        count += 1;
        total += i64::from(value);
        maximum = match maximum {
            None => Some(value),
            Some(current) => {
                if current > value {
                    Some(current)
                } else {
                    Some(value)
                }
            }
        };
    }
    (count, total, maximum)
}

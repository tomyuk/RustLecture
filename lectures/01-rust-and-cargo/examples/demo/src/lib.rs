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

#[cfg(test)]
mod tests {
    use super::summarize;
    #[test]
    fn sample_matches_the_slide() {
        assert_eq!(summarize(&[5, -2, 8]), (3, 11, Some(8)));
    }
    #[test]
    fn empty_input_does_not_invent_a_maximum() {
        assert_eq!(summarize(&[]), (0, 0, None));
    }
}

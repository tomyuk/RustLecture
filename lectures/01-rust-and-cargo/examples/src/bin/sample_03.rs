fn summarize(values: &[i32]) -> (usize, i64, Option<i32>) {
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

fn main() {
    println!("{:?}", summarize(&[5, -2, 8]));
}

#[cfg(test)]
mod tests {
    use super::summarize;

    #[test]
    fn empty_input_has_no_maximum() {
        assert_eq!(summarize(&[]), (0, 0, None));
    }

    #[test]
    fn handles_negative_and_single_values() {
        assert_eq!(summarize(&[-5, -2]), (2, -7, Some(-2)));
        assert_eq!(summarize(&[8]), (1, 8, Some(8)));
    }
}

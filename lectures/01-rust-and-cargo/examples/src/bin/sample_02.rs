fn label(count: usize) -> &'static str {
    if count == 0 { "empty" } else { "records" }
}

fn main() {
    let mut count = 0;
    for _value in [10, 20, 30] {
        count += 1;
    }
    assert_eq!(label(count), "records");
    println!("count={count}");
}

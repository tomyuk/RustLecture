fn main() {
    let mut count = 0;
    for _value in [10, 20, 30] {
        count += 1;
    }
    let label = if count == 0 { "empty" } else { "records" };
    println!("count={count}");
    println!("label={label}");
}

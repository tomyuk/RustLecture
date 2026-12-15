fn main() {
    let label = if true { 1 } else { "one" }; // error[E0308]: 分岐の型が整数と &str で食い違う
    println!("{label}");
}

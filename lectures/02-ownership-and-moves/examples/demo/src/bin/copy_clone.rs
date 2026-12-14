use lecture02_demo::keep_and_mark;

fn main() {
    let count: i32 = 3;
    let mut copied = count;
    copied += 1;
    println!("count={count} copied={copied}");
    let (original, marked) = keep_and_mark(String::from("INFO"));
    println!("original={original}");
    println!("marked={marked}");
}

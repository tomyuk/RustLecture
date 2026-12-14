use lecture02_reference::{keep_and_mark, mark_and_measure};

fn main() {
    let (marked, original_bytes) = mark_and_measure(String::from("記録"));
    println!("marked={marked} original_bytes={original_bytes}");
    let (original, marked) = keep_and_mark(String::from("INFO"));
    println!("original={original} marked={marked}");
}

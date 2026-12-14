use lecture02_demo::mark_and_measure;

fn main() {
    let raw = String::from("記録");
    let (marked, original_bytes) = mark_and_measure(raw);
    println!("marked={marked}");
    println!("original_bytes={original_bytes}");
}

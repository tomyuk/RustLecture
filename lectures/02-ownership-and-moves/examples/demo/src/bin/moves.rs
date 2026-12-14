fn main() {
    let source = String::from("INFO boot");
    println!("before: {source}");
    let mut destination = source;
    destination.push_str(" [checked]");
    println!("after: {destination}");
}

fn consume(record: String) {
    println!("{record}");
}

fn main() {
    let raw = String::from("INFO");
    consume(raw);
    println!("{raw}");
}

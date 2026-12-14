fn main() {
    println!("outer: begin");
    {
        let record = String::from("INFO boot");
        println!("inner: {record}");
    }
    println!("outer: end");
}

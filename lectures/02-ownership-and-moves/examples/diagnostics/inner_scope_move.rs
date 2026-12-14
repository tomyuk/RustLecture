fn main() {
    let outer = String::from("INFO");
    {
        let inner = outer;
        println!("{inner}");
    }
    println!("{outer}");
}

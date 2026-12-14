use lecture01_reference::{summarize, summarize_nonnegative};

fn main() {
    let values = [5, -2, 8];
    println!("all={:?}", summarize(&values));
    println!("nonnegative={:?}", summarize_nonnegative(&values));
}

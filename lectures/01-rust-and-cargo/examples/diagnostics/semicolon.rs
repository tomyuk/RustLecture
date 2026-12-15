fn answer() -> i32 {
    42; // error[E0308]: セミコロンで文になり、戻り値が () になる
}

fn main() {
    println!("{}", answer());
}

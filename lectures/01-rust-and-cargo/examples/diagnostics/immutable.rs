fn main() {
    let count = 0;
    count += 1; // error[E0384]: 不変な変数へ二度目の代入
    println!("{count}");
}

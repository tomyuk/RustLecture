// 期待する診断: error[E0369]（T に比較の境界がないので > が使えない）
// ジェネリック関数の本体は、どの T でも成り立つ操作しか使えない。
// 直し方: fn largest<T: PartialOrd + Copy>(items: &[T]) -> T と境界を書く。
fn largest<T: Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 7, 5]));
}

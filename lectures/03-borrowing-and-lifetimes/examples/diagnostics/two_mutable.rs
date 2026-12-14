// 同じ String への可変参照を、同時に二つ使おうとする。
// 期待する診断：error[E0499]: cannot borrow `text` as mutable more than once at a time
fn main() {
    let mut text = String::from("a");
    let first = &mut text;
    let second = &mut text; // first がまだ後で使われるので、二つ目は作れない
    second.push('c');
    first.push('b');
    println!("{text}");
}

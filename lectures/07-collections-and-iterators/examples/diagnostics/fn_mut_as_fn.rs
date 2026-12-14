// 期待する診断: error[E0594]（cannot assign to `count`, as it is a captured variable in a `Fn` closure）
// apply_all は F: Fn を要求する。Fn のクロージャは捕まえた変数を読むことしかできない。
// count を書き換えるクロージャは FnMut なので、この関数には渡せない。
// 直し方: 境界を F: FnMut(&str) にし、引数を mut f で受け取る。
fn apply_all<F: Fn(&str)>(lines: &[&str], f: F) {
    for line in lines {
        f(line);
    }
}

fn main() {
    let mut count = 0;
    apply_all(&["INFO|a", "ERROR|b"], |line| {
        if line.starts_with("ERROR") {
            count += 1;
        }
    });
    println!("{count}");
}

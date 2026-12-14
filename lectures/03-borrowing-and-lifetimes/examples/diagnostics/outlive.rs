// longer の戻り値を、片方の入力が破棄された後まで使おうとする。
// 期待する診断：error[E0597]: `right` does not live long enough
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn main() {
    let left = String::from("long");
    let result;
    {
        let right = String::from("x");
        result = longer(&left, &right); // 戻り値は right が有効な間しか使えない
    } // right はここで破棄される
    println!("{result}"); // 実際に返ったのは left でも、型の約束としては right の寿命に縛られる
}

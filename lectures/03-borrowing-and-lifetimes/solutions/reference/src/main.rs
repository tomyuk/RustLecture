use lecture03_reference::*;
fn main() {
    let mut line = String::from("INFO|起動しました");
    let (level, message) = split_record(&line).expect("固定例は有効");
    println!("level={level} message={message}");
    mark_in_place(&mut line);
    println!("{line}");
}

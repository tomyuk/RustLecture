use lecture05_reference::*;
fn main() {
    let records = parse_text("INFO|起動\nWARN|注意").expect("固定例は有効");
    println!("records={}", records.len());
    println!("{}", parse_text("INFO|ok\nBAD|x").unwrap_err());
}

use lecture06_reference::*;
fn main() {
    let data = vec![Record::new(Level::Warn, "注意".into())];
    let mut sink = MemorySink::default();
    publish(&data, &mut sink).expect("メモリへの出力");
    print!("{}", sink.values[0]);
}

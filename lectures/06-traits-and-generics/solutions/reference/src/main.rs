use lecture06_reference::*;

fn main() {
    // data は main が所有する。publish には &data（スライスへの共有参照）を渡す。
    let data = vec![Record::new(Level::Warn, "注意".into())];
    // MemorySink の Error は Infallible。expect が失敗する経路は型の上で存在しない。
    let mut sink = MemorySink::default();
    publish(&data, &mut sink).expect("メモリへの出力");
    print!("{}", sink.values[0]);
}

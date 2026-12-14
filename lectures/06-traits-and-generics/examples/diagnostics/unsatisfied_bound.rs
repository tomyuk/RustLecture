// 期待する診断: error[E0277]（引数の型が trait 境界を満たさない）
// publish は S: Sink を要求するが、String は Sink を実装していない。
// 直し方: Sink を実装した型を渡す。String に追記したいなら newtype を作って実装する。
trait Sink {
    fn emit(&mut self, line: &str);
}

fn publish<S: Sink>(sink: &mut S) {
    sink.emit("INFO=1 WARN=0 ERROR=0");
}

fn main() {
    let mut text = String::new();
    publish(&mut text);
}

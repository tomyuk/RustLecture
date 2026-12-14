// 期待する診断: error[E0191]（関連型 Error を指定していない trait object）
// dyn Sink と書くだけでは、emit が返す Result<(), Self::Error> の型が決まらない。
// 直し方: &mut dyn Sink<Error = std::io::Error> のように関連型を固定する。
trait Sink {
    type Error;
    fn emit(&mut self) -> Result<(), Self::Error>;
}

fn bad(_: &mut dyn Sink) {}

fn main() {}

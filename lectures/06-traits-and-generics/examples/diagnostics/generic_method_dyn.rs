// 期待する診断: error[E0038]（dyn 互換でない trait を trait object にした）
// ジェネリックなメソッド emit_all<I> は、呼び出しごとに別の実体が生成される。
// vtable には有限個の関数しか並べられないので、dyn Exporter は作れない。
// 直し方: 引数を &[String] にする、またはメソッドに where Self: Sized を付けて dyn から外す。
trait Exporter {
    fn emit_all<I: IntoIterator<Item = String>>(&mut self, lines: I);
}

struct Console;

impl Exporter for Console {
    fn emit_all<I: IntoIterator<Item = String>>(&mut self, lines: I) {
        for line in lines {
            println!("{line}");
        }
    }
}

fn main() {
    let mut console = Console;
    let exporter: &mut dyn Exporter = &mut console;
    let _ = exporter;
}

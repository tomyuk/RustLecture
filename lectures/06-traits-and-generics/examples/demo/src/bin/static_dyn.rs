//! 第6節：同じ出力先を、ジェネリクスと trait object の二通りで呼ぶ。
use logsum::model::*;
use logsum::sink::*;
use logsum::summary::*;
use std::io;

fn main() -> io::Result<()> {
    let records = vec![
        Record::new(Level::Info, "起動"),
        Record::new(Level::Error, "接続失敗"),
    ];

    // 静的ディスパッチ：publish::<WriterSink<Vec<u8>>> がコンパイル時に生成される。
    let mut bytes = WriterSink(Vec::new());
    publish(&Summary::from_records(&records), &mut bytes)?;
    print!("static: {}", String::from_utf8_lossy(&bytes.0));

    // 動的ディスパッチ：型の異なる出力先を一つの Vec に並べられる。
    // Box<dyn ...> は中身の所有者。Vec が落ちると各 WriterSink も drop される。
    let mut sinks: Vec<Box<dyn SummarySink<Error = io::Error>>> = vec![
        Box::new(WriterSink(Vec::new())),
        Box::new(WriterSink(io::stdout())),
    ];
    for sink in &mut sinks {
        // sink は &mut Box<dyn ...>。as_mut() で &mut dyn ... を取り出して渡す。
        publish_dyn(&Summary::from_records(&records), sink.as_mut())?;
    }
    println!("dyn: {} sinks", sinks.len());

    // 大きさの比較：&dyn は「データへのポインタ + vtable へのポインタ」の二語。
    println!(
        "size_of &WriterSink<Vec<u8>> = {}, &dyn SummarySink = {}",
        std::mem::size_of::<&WriterSink<Vec<u8>>>(),
        std::mem::size_of::<&dyn SummarySink<Error = io::Error>>()
    );
    Ok(())
}

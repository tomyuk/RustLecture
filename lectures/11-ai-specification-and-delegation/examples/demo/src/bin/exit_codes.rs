//! 第3・7節：`--fail-on` の契約を、終了コードの表として確かめる。
//!
//! 完成例の logsum のバイナリを使わず、ライブラリの `gate::judge` で判定を表にする。
//! CLI の契約（終了コード0・1・2・3）のうち、3 を決める部分だけがここに現れる。
use logsum::Level;
use logsum::gate::judge;
use logsum::parse::{Policy, parse_text};

fn main() {
    let cases = [
        (
            "ERROR なし",
            "INFO|a\nWARN|b\n",
            Policy::Stop,
            Some(Level::Error),
        ),
        (
            "ERROR あり",
            "INFO|a\nERROR|b\n",
            Policy::Stop,
            Some(Level::Error),
        ),
        (
            "WARN 以上",
            "WARN|a\nERROR|b\n",
            Policy::Stop,
            Some(Level::Warn),
        ),
        ("指定なし", "ERROR|a\n", Policy::Stop, None),
        (
            "読み飛ばした行",
            "INFO|a\nERROR\n",
            Policy::Skip,
            Some(Level::Error),
        ),
    ];
    for (name, text, policy, fail_on) in cases {
        let parsed = parse_text(text, policy).expect("Skip か、正しい入力");
        let verdict = judge(&parsed, fail_on);
        println!("{name}: {verdict:?} (exit {})", verdict.exit_code());
    }
    // 不正な行で止まる場合は judge まで進まない。終了コード1は app::run の Err から来る。
    println!(
        "不正な行   -> {:?}",
        parse_text("ERROR\n", Policy::Stop).map(|_| ())
    );
}

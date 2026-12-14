// 期待する診断: error[E0308]（mismatched types: expected `u32`, found future）
// async fn を呼ぶと、戻り値は u32 ではなく「u32 を将来返す Future」になる。
// 呼んだだけでは本体は一行も動いていない。
// 直し方: async の文脈の中で value().await と書く。main から使うならランタイムの block_on に渡す。
async fn value() -> u32 {
    7
}

fn main() {
    let n: u32 = value();
    println!("{n}");
}

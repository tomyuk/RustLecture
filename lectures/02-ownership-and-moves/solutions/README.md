# 第2回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成コードはreference/src/lib.rs、10テストはreference/tests/records.rsにある。

```sh
cd reference
cargo test --locked
cargo run --locked
```

## A：受け取った値を引き継ぐ

mark_recordはmut record: Stringとして受け取り、push_strの後でrecordを返す。原文を別の所有値として残す仕様ではないのでcloneは不要。呼び出し元は戻り値を受け取る。

## B：必要な情報を移動前に取り出す

mark_and_measureはrecord.len()で加工前の長さを保存し、recordをmark_recordへ渡す。返されたmarkedとバイト数をタプルで返す。加工後に測れば、コンパイルは通っても仕様のテストに失敗する。

## 事後課題：独立した二つのString

keep_and_markはoriginal.clone()を一度呼び、その複製をmark_recordへ渡す。元のStringと加工済みStringを両方返す。ここでcloneを使う理由は、原文と加工結果を独立して保持・変更する要求があるため。

## E0382の修正版

代入の例は、移動後の値だけ必要ならdestinationだけを表示する。移動前の表示が必要なら順序を前へ動かす。原文も独立して必要ならcloneする。関数の例は、加工したStringを返して別の名前で受け取る。本回ではこの方法を中心に使う。読むだけなら借用も候補になる。

内側のスコープの例は、次のように値を外へ返せる。

```rust
fn main() {
    let outer = String::from("INFO");
    let returned = {
        let inner = outer;
        println!("{inner}");
        inner
    };
    println!("{returned}");
}
```

## よくある誤り

- mutを付ければ移動後も使えると思う：可変性と所有権を混同している。
- lenを文字数と呼ぶ：今回の仕様はUTF-8バイト数。
- 末尾のrecordにセミコロンを付ける：Stringを返せなくなる。
- cloneで全エラーを消す：A・Bの受け渡しを追う目的を失う。
- cloneは何の型でも深い複製だと言う：Stringの性質をClone一般へ広げている。

テスト成功だけで「複製なし」を証明したとはしない。A・Bのソースと所有権図も確認する。

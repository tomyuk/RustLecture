//! 一行を借用のまま切り分ける。
//!
//! この module の関数はどれも、入力の `&str` の一部を指す参照を返す。
//! 新しい `String` を作らないので、呼び出し元が入力を持ち続けている間だけ結果を使える。

/// 一行を「レベル」と「メッセージ」に分けた結果。
///
/// 二つのフィールドは、どちらも元の行の一部を指す。`'a` は「元の行が生きている期間」を表す。
/// 構造体が参照を持つときは、型にも寿命パラメータを書く必要がある。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineView<'a> {
    /// `|` の左側。前後の空白は取り除く。
    pub level: &'a str,
    /// `|` の右側。前後の空白は取り除く。二つ目以降の `|` はメッセージに含める。
    pub message: &'a str,
}

/// 一行を最初の `|` で分ける。
///
/// `|` がない行、レベルかメッセージが空の行には `None` を返す。
/// 戻り値の参照は `line` を借りているので、寿命注釈は省略規則で `line` と結び付く。
pub fn split_line(line: &str) -> Option<LineView<'_>> {
    // split_once は最初の区切りだけで分ける。"INFO|a|b" は ("INFO", "a|b") になる。
    let (level, message) = line.split_once('|')?;
    // trim も新しい文字列を作らず、元の範囲を狭めた参照を返す。
    let (level, message) = (level.trim(), message.trim());
    if level.is_empty() || message.is_empty() {
        return None;
    }
    Some(LineView { level, message })
}

/// 本文から、空行と `#` で始まる注釈行を除いた行を返す。
///
/// `Vec<&str>` の各要素は `text` の一部を指す。`Vec` 自体は新しく確保するが、文字列は複製しない。
pub fn content_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// いちばん長いメッセージを返す。同じ長さなら先に現れたものを返す。
///
/// 戻り値の `'a` は、`views` というスライスの寿命ではなく、各 `LineView` が指す元の本文の寿命。
/// そのため、`views` を捨てたあとでも、本文が生きていれば結果を使える。
pub fn longest_message<'a>(views: &[LineView<'a>]) -> Option<&'a str> {
    let mut best: Option<&'a str> = None;
    for view in views {
        // 文字数ではなくバイト数で比べる。日本語は1文字3バイトになる点に注意する。
        match best {
            Some(current) if current.len() >= view.message.len() => {}
            _ => best = Some(view.message),
        }
    }
    best
}

/// レベルの表記を大文字にそろえる。呼び出し元の `String` をその場で書き換える。
///
/// `&mut String` を受け取るので、所有権は呼び出し元に残る。
/// 長さが変わりうる操作なので、`&mut str` ではなく `&mut String` を受け取る。
#[allow(clippy::ptr_arg)] // 長さを変える可能性を型で示すため、あえて &mut String を受け取る
pub fn normalize_level(level: &mut String) {
    let upper = level.trim().to_uppercase();
    // clear と push_str は既存の領域を使い回す。容量が足りなければ確保し直す。
    level.clear();
    level.push_str(&upper);
}

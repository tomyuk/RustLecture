# 共通のログデータ

Author: Tomoyuki Kano

- sample.log：INFO 2件、WARN 1件、ERROR 1件。日本語を含む正常例。
- invalid.log：2行目が未対応のDEBUG。
- empty.log：0バイトの空ファイル。

一行はLEVEL|message。レベルは大文字のINFO・WARN・ERROR。最初の区切りだけを分け、後続の区切りや空白はメッセージへ残す。空メッセージ・空行は不正、空ファイルは正常。UTF-8、LF/CRLFを扱う。CSV全般の引用符・エスケープは実装しない。

第3回のsplit_recordは借用のための形式分割で、レベルの妥当性は検査しない。第4回で型、第5回で上記の厳密な検証を導入する。この段階差を同一のAPI保証と見なさない。

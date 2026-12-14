# 第11回 AIへの委任例

Author: Tomoyuki Kano

状態：実送信していない依頼文例。

目的：利用者がWARN以上を選んで集計できるようにする。対象は第11回starterのparse_argsとsummarize_filtered。contractsと期待出力を変更しない。ログ形式はLEVEL|message、INFO/WARN/ERRORのみ。全行を厳密に解析してからレベル抽出する。既定PATH呼び出し、空ファイル正常、空行不正、終了コード0/1/2、stdout/stderr境界を保存する。

入力：`PATH`または`--min-level INFO|WARN|ERROR PATH`。`--help`は従来どおりPATHである。新たに予約した`--min-level`というファイルは`./--min-level`で指定する。OS文字列のPATHを不必要にUTF-8へ変換しない。

非目標：非同期化、外部通信、依存追加、APIキー利用、プロトタイプの統合、Git操作、PR作成。

先に受け入れ条件と不明点を説明し、Redを確認する。実装後にtest/fmt/clippyを実行し、変更ファイル・実行コマンド・観測した結果・未実施の検証・契約への意味差分を報告する。失敗を通すために期待値を変えない。実行できなければその理由を明記し、実行済みとしない。


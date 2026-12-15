//! logsum：`LEVEL|message` 形式のログを読み、検証・抽出・集計するCLI。
//!
//! 第4回の段階では、借用で切り分けた行（第3回）を、所有する型 `Record` に変換する。
//! 処理の進み具合は `RunState` という enum で表し、ありえない状態を型で作れないようにする。

pub mod line;
pub mod model;

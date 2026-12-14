# ADR-002：模擬リリースゲートはAcceptのみ自動通過

Author: Tomoyuki Kano

状態：教材で用いる保守的なローカル方針。原標準の追加的な教学上の制約として明示する。

Context：原標準はAccept with Follow-up Issueも判定として持つが、模擬パケットだけではIssueの実在やリスクを審査できない。

Decision：WorkPacketは識別子付きFollow-upを構造上許容する。ReleasePacketはAcceptのみを自動通過し、それ以外を人による再審査へ戻す。

Alternatives：ReleaseにもFollow-upを許すには、実在確認、既知リスク、許容判断を持つ拡張モデルが必要。単に次Manifestがあることだけでは代替しない。

Consequences：原標準が一律に条件付きリリースを禁じるという意味ではない。模擬パケットの成功を、本物のCIやリリースの承認として使用しない。

T-RDE：原標準より強い局所ルールを追加した点を保存せず隠すことが逸脱リスク。将来拡張時は人のリスク判断と外部証拠を契約へ追加する。

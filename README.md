# Plumbline ｜ AI Coding 時代の設計書を再設計する

R&D 議論ノート v0.3 ｜ 2026-12-23 ｜ レビュー前

**一つの業務ルールを変更したとき、何を一度だけ直せば、PO・開発者・AI が、それぞれ必要な範囲で、期待と実態の差を見られるか。**

会計設計書に「返金できる」、API 一覧に「呼び出せる」と書かれていても、権限・金額・例外処理まで合っているとは限らない。設計書ごとに同じ事実を転記する作業をなくし、どの主張を何で確認したかまで自動で組み立てたい。

## 最初のレビュー

[レビュー票](REVIEW.md) に仮案と反対案を併記した。まず DISCUSSION001〜DISCUSSION003 で「何を残すか」「何を標準に委ねるか」「何が見えれば使えるか」を決める。[払い戻しの例](examples/refund.md) は出力を見て判断するための架空の事例。

| 議論 | 決めること | 実装への接続 |
|---|---|---|
| [DISCUSSION001 意思と正本](main/DISCUSSION001-intent.md) | 誰が何を決め、どこから導出できるか | 入力モデル |
| [DISCUSSION002 SysML v2](main/DISCUSSION002-sysml.md) | 標準の使用範囲と外部実装 | 取込・変換境界 |
| [DISCUSSION003 設計書を作るコード](main/DISCUSSION003-views.md) | 何をどんな関心で取り出すか | ビュー定義と生成物 |
| [DISCUSSION004 整合性](main/DISCUSSION004-evidence.md) | 最新・一致・不明をどう区別するか | 根拠と検証の規則 |
| [DISCUSSION005 実装計画](main/DISCUSSION005-roadmap.md) | どの実験結果で本実装に進むか | 工程と受け入れ条件 |

## 議論を再開する場所

- [これまでの経緯と旧論点 TOPIC001〜TOPIC020 の対応](history.md)
- [サブ議論の一覧と再開条件](side/README.md)
- [参考資料と各資料の使いどころ](references.md)

## ID の読み方

論点は `DISCUSSION001`、その配下の子論点は `DISCUSSION001-SUB001` と表す。子の番号は親ごとに 001 から採番し、参照には親を含む完全な ID を使う。タイトルや掲載順を変えても ID は維持し、欠番は再利用しない。

親は結論を最初に反映する論点を一つ選ぶ。ほかの論点からは関連リンクで参照する。親を変更する場合に限り、新しい ID を採番して旧 ID からの対応を [履歴](history.md) に残す。

| ID の例 | 種類 | 対象 |
|---|---|---|
| [DISCUSSION003](main/DISCUSSION003-views.md) | 親論点 | 設計書を作るコード |
| [DISCUSSION003-SUB001](side/DISCUSSION003-SUB001-comments.md) | 子論点 | コードコメント |
| [TEST001](main/DISCUSSION005-roadmap.md) | 検証ケース | 残額の境界値 |
| [BIZREQ001](examples/refund.md) | 業務要求 | PO が求める過払い防止 |
| [TECHREQ001](examples/refund.md) | 技術要求 | 開発者が求める依存の分離 |
| [TOPIC001](history.md) | 旧論点 | 当初の議論の索引 |

## 位置付け

**本人の方針**は会話で明示された希望、**仮案**は検討用の具体化、**実験**は未実施の検証を指す。SysML v2 の採用範囲、払い戻しの例、技術選定、合格基準は未決定。ここにある Markdown は研究の議事記録。将来のシステムに入力する機械可読な仕様とは役割が異なる。

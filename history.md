# 議論の経緯と索引

[概要](README.md) ・ [レビュー](REVIEW.md)

## 出発点

AI の実装速度が上がるほど、設計書の追記、コードとの照合、開発者の理解が追い付かない。PO は業務上の結果とコスト・通信制約に関心があり、開発者は説明責任と開発効率の両方を担う。Agent は変更可能な範囲と検証方法を知る必要がある。仕様を起点にすると、そもそも何のためにその仕様を選んだのかが消える。

## v0.1 から v0.2 への修正

| 初期仮説 | 本人の指摘を反映した方向 |
|---|---|
| 種別ごとに独立した正本を持つ | 管理を最小化し、再計算できるものを切り分ける |
| PO・開発者・Agent ごとに文書を用意する | 同じ人でも会計、認証、個別機能で問いが変わる。組み立て方をコード化する |
| 重要な箇所だけ形式化 | 内部表現はすべて形式化することを目標にする。証明範囲は別途選ぶ |
| 技術名や慣れを希望として扱う | 維持したい品質と理由に掘り下げる。慣れだけを技術要望に昇格させない |
| 個人の理解状態を管理する | 必要性は未判断。閲覧時の関心と前提知識でどこまで足りるかを調べる |
| PO がシミュレーターで確認する | レンダリング結果か開発者の報告で確認できればよい。操作機能は必須でない |

初期に比較したのは、文書中心、グラフ、形式仕様、実行可能なシミュレーション、差分管理の5案。現時点の軸はグラフ・形式仕様・差分管理の組み合わせ。v0.3 ではその実現方法として SysML v2 を検討する。独自 DSL の開発は決まっていない。

## 論点 ID の整理

最初の GitHub 版では主議論とサブ議論を別々に採番したため、子だけを見ても論点であることや所属が分かりにくかった。現在は [親論点と子論点の対応](side/README.md) から双方をたどれる。下表の TOPIC は初期の質問を振り返るための固定番号で、現行の論点は DISCUSSION から始まる。

## 旧論点から探す

| 旧論点 ID | 論点 | 続き |
|---|---|---|
| TOPIC001 | 設計書の目的と最上位 | [DISCUSSION001](main/DISCUSSION001-intent.md)・[DISCUSSION003](main/DISCUSSION003-views.md) |
| TOPIC002 | SSOT | [DISCUSSION001](main/DISCUSSION001-intent.md) |
| TOPIC003 | 保存と生成 | [DISCUSSION003](main/DISCUSSION003-views.md) |
| TOPIC004 | AI の変更権限 | [DISCUSSION001](main/DISCUSSION001-intent.md)・[DISCUSSION001-SUB002](side/DISCUSSION001-SUB002-agent.md) |
| TOPIC005 | 自然言語の排除 | [DISCUSSION002-SUB001](side/DISCUSSION002-SUB001-formal.md) |
| TOPIC006 | PO の確認 | [DISCUSSION003](main/DISCUSSION003-views.md) |
| TOPIC007 | 開発者の理解 | [DISCUSSION005-SUB001](side/DISCUSSION005-SUB001-understanding.md) |
| TOPIC008 | 理解の遅れ | [DISCUSSION005-SUB001](side/DISCUSSION005-SUB001-understanding.md) |
| TOPIC009 | コードからの逆生成 | [DISCUSSION004](main/DISCUSSION004-evidence.md) |
| TOPIC010 | 独自言語 | [DISCUSSION002](main/DISCUSSION002-sysml.md) |
| TOPIC011 | AI の改善案 | [DISCUSSION001-SUB002](side/DISCUSSION001-SUB002-agent.md) |
| TOPIC012 | 品質評価 | [DISCUSSION005](main/DISCUSSION005-roadmap.md) |
| TOPIC013 | 生成コードの表現力 | [DISCUSSION003](main/DISCUSSION003-views.md) |
| TOPIC014 | 原始情報と導出情報 | [DISCUSSION001](main/DISCUSSION001-intent.md) |
| TOPIC015 | 意思の粒度 | [DISCUSSION001-SUB001](side/DISCUSSION001-SUB001-intent-skill.md) |
| TOPIC016 | 意思を整理する Skill | [DISCUSSION001-SUB001](side/DISCUSSION001-SUB001-intent-skill.md) |
| TOPIC017 | 完全形式化の限界 | [DISCUSSION002-SUB001](side/DISCUSSION002-SUB001-formal.md) |
| TOPIC018 | コメントの役割 | [DISCUSSION003-SUB001](side/DISCUSSION003-SUB001-comments.md) |
| TOPIC019 | 設計書そのものの検証 | [DISCUSSION004](main/DISCUSSION004-evidence.md) |
| TOPIC020 | グラフの完全性・再構築 | [DISCUSSION004](main/DISCUSSION004-evidence.md)・[DISCUSSION004-SUB001](side/DISCUSSION004-SUB001-graph.md) |

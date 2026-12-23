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

## 旧論点から探す

| 旧論点 ID | 論点 | 続き |
|---|---|---|
| TOPIC001 | 設計書の目的と最上位 | [MAIN001](main/MAIN001-intent.md)・[MAIN003](main/MAIN003-views.md) |
| TOPIC002 | SSOT | [MAIN001](main/MAIN001-intent.md) |
| TOPIC003 | 保存と生成 | [MAIN003](main/MAIN003-views.md) |
| TOPIC004 | AI の変更権限 | [MAIN001](main/MAIN001-intent.md)・[SUB005](side/SUB005-agent.md) |
| TOPIC005 | 自然言語の排除 | [SUB002](side/SUB002-formal.md) |
| TOPIC006 | PO の確認 | [MAIN003](main/MAIN003-views.md) |
| TOPIC007 | 開発者の理解 | [SUB004](side/SUB004-understanding.md) |
| TOPIC008 | 理解の遅れ | [SUB004](side/SUB004-understanding.md) |
| TOPIC009 | コードからの逆生成 | [MAIN004](main/MAIN004-evidence.md) |
| TOPIC010 | 独自言語 | [MAIN002](main/MAIN002-sysml.md) |
| TOPIC011 | AI の改善案 | [SUB005](side/SUB005-agent.md) |
| TOPIC012 | 品質評価 | [MAIN005](main/MAIN005-roadmap.md) |
| TOPIC013 | 生成コードの表現力 | [MAIN003](main/MAIN003-views.md) |
| TOPIC014 | 原始情報と導出情報 | [MAIN001](main/MAIN001-intent.md) |
| TOPIC015 | 意思の粒度 | [SUB001](side/SUB001-intent-skill.md) |
| TOPIC016 | 意思を整理する Skill | [SUB001](side/SUB001-intent-skill.md) |
| TOPIC017 | 完全形式化の限界 | [SUB002](side/SUB002-formal.md) |
| TOPIC018 | コメントの役割 | [SUB003](side/SUB003-comments.md) |
| TOPIC019 | 設計書そのものの検証 | [MAIN004](main/MAIN004-evidence.md) |
| TOPIC020 | グラフの完全性・再構築 | [MAIN004](main/MAIN004-evidence.md)・[SUB006](side/SUB006-graph.md) |

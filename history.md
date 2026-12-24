# 議論の経緯と索引

[概要](README.md) ・ [議論の現在地](REVIEW.md)

## 出発点

AI の実装速度が上がるほど、設計書の追記、コードとの照合、開発者の理解が追い付かない。PO は業務上の結果とコスト・通信制約に関心があり、開発者は説明責任と開発効率の両方を担う。Agent は変更可能な範囲と検証方法を知る必要がある。仕様を起点にすると、そもそも何のためにその仕様を選んだのかが消える。

## v0.1 から v0.2 への修正

| 初期仮説 | 本人の指摘を反映した方向 |
|---|---|
| 種別ごとに独立した正本を持つ | 管理を最小化し、再計算できるものを切り分ける |
| PO・開発者・Agent ごとに文書を用意する | 同じ人でも会計、認証、個別機能で問いが変わる。組み立て方をコード化する |
| 重要な箇所だけ形式化 | 内部表現はすべて形式化することを目標にする。証明範囲は別途選ぶ |
| 技術名や慣れを希望として扱う | 維持したい品質と理由に掘り下げる。慣れだけを技術要望に昇格させない |
| 個人の理解状態を管理する | 当時は保留。v0.5 で個人の理解状態は管理対象外と決定 |
| PO がシミュレーターで確認する | レンダリング結果か開発者の報告で確認できればよい。操作機能は必須でない |

初期に比較したのは、文書中心、グラフ、形式仕様、実行可能なシミュレーション、差分管理の5案。現時点の軸はグラフ・形式仕様・差分管理の組み合わせ。v0.3 ではその実現方法として SysML v2 を検討する。独自 DSL の開発は決まっていない。

## v0.3 から v0.4 へ（2026-12-24）

「一つのルールを変えたときに何を一度だけ直すか」という課題に立ち返り、読む順を背景、目的、概念、設計書、品質、実現方法、検証へ変更した。既存 ID とパスは維持した。今回の結論は [議論の現在地](REVIEW.md) を参照。

| 以前の論点 | 整理した内容 |
|---|---|
| ロール別に文書を用意するか | まず各ロールの意図と必要な情報を定義し、関心に応じた表示を組み立てる |
| 3 ロールの設計書 | 人間の理解と Agent の機械的な探索・検証で出力の目的を分ける |
| 一つの文書で完結するか | 体系的な具体化と関心による横断という役割を分ける。提供形態とは別の軸 |
| 標準化と柔軟性 | 内部の意味を章立てから分離し、標準構成と既存案件への適応を両立する |
| AI が判断できる条件 | 当時の委任と以後の変更権限を分け、提供・承認などの事実に結び付ける |
| SysML v2 | 概念設計に対する実現候補として並行調査する。採用範囲は未決定 |

## v0.4 から v0.5 へ（2026-12-24）

AI による実装が進んでも、開発主体の間で共有する意味や責任分担の調整が残る。設計書の自動生成から、試作を通して何を決めるか、プロダクトを運営するために何を理解するかまで議論が広がった。

- [DISCUSSION006](main/DISCUSSION006-design.md) を追加。Q8・Q10・Q12 をまとめ、試作時の挙動、合意、提供、検証を区別した。事前設計の判断基準と成熟度の単位は保留。
- [DISCUSSION005-SUB001](side/DISCUSSION005-SUB001-understanding.md) で Q9・Q11 を整理。初期に保留していた個人の理解状態の管理は対象外とした。「潜在的関心」という案を取り下げ、役割から生じる理解要件と本人の関心を分けた。
- [用語案](concept/model.md) では仕様書・設計書・学習資料の目的を分けた。v0.4 の「体系的・関心別」は情報の組み立て方として維持する。

残論点の列挙時に挙げた DISCUSSION007〜013 は仮番号。継続する論点は [議論の現在地](REVIEW.md) と既存の関連文書で扱う。

## v0.5 から v0.6 へ（2026-12-24）

試作から得た実態を正しく書けても、そもそも望んでいたものを作れたとは限らない。第一プロト以前に人の意思をどう発見し、その後の具体化でどう確かめ直すかに議論を広げた。

- [概念モデル](concept/model.md)で由来の追跡・要求の充足・文書の導出を区別する方針を確認した。[DISCUSSION004](main/DISCUSSION004-evidence.md) と [試験計画](main/DISCUSSION005-roadmap.md) に、それぞれ一つだけ崩す例を加えた。
- [DISCUSSION006](main/DISCUSSION006-design.md) に問診、案への反応、段階的な具体化の仮説を追加した。第一プロト前の共通手順、事前設計の境界、成熟度の管理粒度は引き続き未決定。

## v0.6 から v0.7 へ（2026-12-25）

第一プロトから仕様書を導くには、実装から取り出せる情報と、試作の前後で記録しないと失われる情報を区別する必要がある。そこで[四つの処理の入出力](concept/model.md)から、情報の持ち方を検討した。

当初は AI 向けの開発コンテキスト D にレンダリング処理を加えて、人間向け文書 E を生成する案を考えた。同じ実装でも決定者が違えば、変更判断に使う D にもその差が必要になる。この例だけで D から E を作れないとは言えない。

一方、作業に必要な参照を集めた D では、別のロールの問いに必要な詳細を省く場合がある。そこで AI もロールの一つとし、D と E を共通内部表現 M から得るビューとして扱う。D のリンク先を読む場合は、そこから取得する情報も生成元に含める。独立した保存領域が必要かは未決定。

[原始情報の議論](main/DISCUSSION001-intent.md)に、実装の検証と各ロールの判断から保持情報を逆算する方法を加えた。正規化の具体的な規則や最小構成は未確定。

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

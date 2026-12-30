# 議論の経緯と索引

[概要](README.md) ・ [議論の現状](REVIEW.md)

## 出発点

AI の実装速度が上がるほど、設計書の更新・コードとの照合・開発者の理解が遅れる。PO の関心は業務上の結果とコスト・通信制約にあり、開発者には説明責任と開発効率の両方が求められる。Agent には変更可能な範囲と検証方法を渡す必要がある。仕様を起点にすると、その仕様を選んだ目的が記録に残らない。

## v0.1 から v0.2 への修正

| 初期仮説 | 本人の指摘を反映した方針 |
|---|---|
| 種別ごとに独立した正本を管理する | 管理対象を最小化し、再計算できる情報を分離する |
| PO・開発者・Agent ごとに文書を用意する | 同じ人でも会計・認証・個別機能で確認事項が異なるため、文書の構成方法をコード化する |
| 重要な箇所だけを形式化する | 内部表現はすべて形式化することを目標とし、証明範囲は別途選択する |
| 技術名や慣れを希望として扱う | 維持したい品質と理由を確認し、慣れだけを根拠に技術要求としない |
| 個人の理解状態を管理する | 当時は保留とし、v0.5 で管理対象外と決定した |
| PO がシミュレーターで確認する | 表示結果か開発者の報告で確認できればよく、操作機能は必須としない |

初期には文書中心・グラフ・形式仕様・実行可能なシミュレーション・差分管理の 5 案を比較した。現時点ではグラフ・形式仕様・差分管理の併用を基本方針とする。v0.3 ではその実装手段として SysML v2 を検討する。独自 DSL の開発は未決定である。

## v0.3 から v0.4 への修正（2026-12-24）

「一つのルールを変更したときに何を一度だけ修正するか」という課題を再検討し、文書の順序を背景・目的・概念・設計書・品質・実装方法・検証に変更した。既存 ID とパスは維持した。最新の結論は [議論の現状](REVIEW.md) に記載している。

| 以前の論点 | 整理した内容 |
|---|---|
| ロール別の文書の必要性 | 最初に各ロールの意図と必要な情報を定義し、関心に応じた表示を生成する |
| 3 ロールの設計書 | 人間の理解と Agent の機械的な探索・検証で出力の目的を分離する |
| 一つの文書で完結させる必要性 | 体系的な具体化と関心別の横断という役割を区別し、提供形態は別の軸として扱う |
| 標準化と柔軟性 | 内部の意味を章構成から分離し、標準構成と既存案件への適応を両立する |
| AI が判断できる条件 | 当時の委任と以後の変更権限を区別し、提供・承認などの事実と関連付ける |
| SysML v2 | 概念設計に対する実装手段の候補として並行して調査する。採用範囲は未決定とする |

## v0.4 から v0.5 への修正（2026-12-24）

AI による実装が普及しても、開発主体の間で共有する意味や責任分担の調整は必要である。議論の対象を設計書の自動生成から、試作を通じた決定事項とプロダクトの運営に必要な理解まで拡大した。

- [DISCUSSION006](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION006-design.md) を追加した。Q8・Q10・Q12 を統合し、試作時の動作・合意・提供・検証を区別した。事前設計の判断基準と成熟度の単位は保留とした。
- [DISCUSSION005-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION005-SUB001-understanding.md) で Q9・Q11 を整理した。初期に保留していた個人の理解状態の管理は対象外とした。「潜在的関心」という案を撤回し、役割から生じる理解要件と本人の関心を区別した。
- [用語案](concept/model.md) では仕様書・設計書・学習資料の目的を区別した。v0.4 の「体系的・関心別」は情報の構成方法として維持する。

残論点の列挙時に使用した DISCUSSION007〜013 は仮番号である。継続する論点は [議論の現状](REVIEW.md) と既存の関連文書で扱う。

## v0.5 から v0.6 への修正（2026-12-24）

試作から得た実態を正確に記述できても、本来の要望に合うものを作成できたとは限らない。第一プロト以前に人の意思を発見する方法と、その後の具体化で再確認する方法まで議論を拡大した。

- [概念モデル](concept/model.md)で由来の追跡・要求の充足・文書の導出を区別する方針を確認した。[DISCUSSION004](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION004-evidence.md) と [試験計画](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION005-roadmap.md) には、それぞれ一つだけ不成立にする例を追加した。
- [DISCUSSION006](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION006-design.md) に、問診・案への反応・段階的な具体化に関する仮説を追加した。第一プロト前の共通手順・事前設計の境界・成熟度の管理粒度は未決定のままである。

## v0.6 から v0.7 への修正（2026-12-25）

第一プロトから仕様書を導出するには、実装から抽出できる情報と試作の前後で記録しなければ失われる情報を区別する必要がある。[四つの処理の入出力](concept/model.md)に基づいて情報の管理方法を検討した。

当初は AI 向けの開発コンテキスト D にレンダリング処理を加え、人間向け文書 E を生成する案を検討した。同じ実装でも決定者が異なる場合は、変更判断に使う D にもその差が必要になる。この例だけでは D から E を生成できないとは断定できない。

作業に必要な参照を集約した D では、別のロールの質問に必要な詳細を省略する場合がある。AI もロールの一つとし、D と E を共通内部表現 M から生成するビューとして扱う。D のリンク先を参照する場合は、参照先から取得する情報も生成元に含める。独立した保存領域の必要性は未決定である。

[原始情報の議論](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION001-intent.md)に、実装の検証と各ロールの判断から保持情報を逆算する方法を追加した。正規化の具体的な規則や最小構成は未確定である。

## v0.7 から v0.8 への修正（2026-12-29）

以前の論点をすべて外し、五つの要素の間にある四つの大課題から論点を定義し直した。共通内部表現の構築とビュー生成を最優先とし、要望・制約の特定を次、実現を最後とした。

共通内部表現のデータ構造と正規化を決めるには、検証に必要な表現能力と生成に必要な表現能力を先に確かめる必要がある。このため [DISC-1 整合性保証](discussions/DISC-1-consistency.md) と [DISC-2 ビューの自動生成](discussions/DISC-2-view-generation.md) を新しく定義した。

- `main/` と `side/` の議論文書 14 件を削除した。内容は [v0.7 の版](https://github.com/gimhiro/plumbline/tree/793cd12)から参照できる。
- `REVIEW.md` には確認済みの方針だけを残した。未決定の論点は引き継いでいない。

## 論点 ID の整理

v0.8 からは `DISC-1` の形式を使い、[ID の規則](README.md#id-の規則)に従って名前と組にして書く。記号だけでは内容が分からないため、2026-12-30 に次のとおり変更した。

| 変更前 | 変更後 |
|---|---|
| DISC-A | DISC-1 整合性保証 |
| DISC-B | DISC-2 ビューの自動生成 |
| BIZREQ001 | BIZREQ-1 過払い防止 |
| BIZREQ002 | BIZREQ-2 部分返金の許可 |
| TECHREQ001 | TECHREQ-1 決済 SDK からの分離 |

次の説明と対応表は v0.7 までの ID を対象とする。

最初の GitHub 版では主議論とサブ議論を別々に採番したため、子論点の ID だけでは種別と所属を判別しにくかった。v0.7 では [親論点と子論点の対応](https://github.com/gimhiro/plumbline/blob/793cd12/side/README.md) から双方を参照できる。次の表の TOPIC は初期の論点を参照するための固定番号であり、v0.7 の論点には DISCUSSION で始まる ID を使った。

## 旧論点の対応表

| 旧論点 ID | 論点 | v0.7 の論点 |
|---|---|---|
| TOPIC001 | 設計書の目的と最上位の情報 | [DISCUSSION001](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION001-intent.md)・[DISCUSSION003](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION003-views.md) |
| TOPIC002 | SSOT | [DISCUSSION001](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION001-intent.md) |
| TOPIC003 | 保存と生成 | [DISCUSSION003](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION003-views.md) |
| TOPIC004 | AI の変更権限 | [DISCUSSION001](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION001-intent.md)・[DISCUSSION001-SUB002](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION001-SUB002-agent.md) |
| TOPIC005 | 自然言語の排除 | [DISCUSSION002-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION002-SUB001-formal.md) |
| TOPIC006 | PO の確認 | [DISCUSSION003](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION003-views.md) |
| TOPIC007 | 開発者の理解 | [DISCUSSION005-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION005-SUB001-understanding.md) |
| TOPIC008 | 開発速度に対する理解の遅延 | [DISCUSSION005-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION005-SUB001-understanding.md) |
| TOPIC009 | コードからの逆生成 | [DISCUSSION004](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION004-evidence.md) |
| TOPIC010 | 独自言語 | [DISCUSSION002](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION002-sysml.md) |
| TOPIC011 | AI の改善案 | [DISCUSSION001-SUB002](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION001-SUB002-agent.md) |
| TOPIC012 | 品質評価 | [DISCUSSION005](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION005-roadmap.md) |
| TOPIC013 | 生成コードの表現力 | [DISCUSSION003](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION003-views.md) |
| TOPIC014 | 原始情報と導出情報 | [DISCUSSION001](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION001-intent.md) |
| TOPIC015 | 意思の粒度 | [DISCUSSION001-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION001-SUB001-intent-skill.md) |
| TOPIC016 | 意思を整理する Skill | [DISCUSSION001-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION001-SUB001-intent-skill.md) |
| TOPIC017 | 完全形式化の限界 | [DISCUSSION002-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION002-SUB001-formal.md) |
| TOPIC018 | コメントの役割 | [DISCUSSION003-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION003-SUB001-comments.md) |
| TOPIC019 | 設計書そのものの検証 | [DISCUSSION004](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION004-evidence.md) |
| TOPIC020 | グラフの完全性と再構築 | [DISCUSSION004](https://github.com/gimhiro/plumbline/blob/793cd12/main/DISCUSSION004-evidence.md)・[DISCUSSION004-SUB001](https://github.com/gimhiro/plumbline/blob/793cd12/side/DISCUSSION004-SUB001-graph.md) |

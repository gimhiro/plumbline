# 参考資料　論点別の読書案内

[概要](README.md) ・ [SysML v2 の検討](main/DISCUSSION002-sysml.md) ・ [サブ議論](side/README.md)

[概念設計](concept/README.md) の背景と、実現可能性を検証する資料を分けて整理した。標準で定義されている内容、実装例、経験報告、研究結果を区別する。リンク先の配布物は更新されるため、検証時には使用版を記録する。

## 概念設計に関する資料

- [IPA ユーザのための要件定義ガイド 第2版](https://www.ipa.go.jp/archive/digital/iot-en-ci/jyouryuu/youkenteigi20190912.html) — [業務フローと例外](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=399) と [個々の業務処理の詳細](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=406) を区別する参考。範囲、抽出条件、詳細度を考える。
- [ISO/IEC/IEEE 42010:2022 公開概要](https://www.iso.org/standard/74393.html) — アーキテクチャ記述、ビューポイントと、記述に用いる手法・ツールの関係を考える。Plumbline の標準構成は検討案であり、規格への適合を主張しない。

### 共通内部表現の十分性と正規化

- [Nash, Segoufin, Vianu (2010) — Views and Queries: Determinacy and Rewriting](https://dbucsd.github.io/paperpdfs/2010_3.pdf) — 与えられた情報から問い合わせの答えが一意に定まるかと、その答えを特定の言語で計算できるかを分ける。[情報を外して差が消えるかを考える方法](main/DISCUSSION001-intent.md)の参考。論文のデータベースビューと Plumbline のロール別ビューは対象が異なる。
- [Clifton — Normalization](https://www.cs.purdue.edu/homes/clifton/cs348/Normalization.pdf) — 冗長な更新、情報を失わない分解、依存関係の保存を検討する資料。要求と観測の独立性や意思決定の由来を何で識別するかは Plumbline 側の課題。

### 試作と事前設計（DISCUSSION006）

- [GOV.UK Service Manual — Making prototypes](https://www.gov.uk/service-manual/design/making-prototypes) — 早期に複数案を試す目的と、本番での利用を判断する条件を分けて考える。
- [NASA Systems Engineering Handbook, §6.3 Interface Management](https://www.nasa.gov/wp-content/uploads/2018/09/nasa_systems_engineering_handbook_0.pdf#page=145) — 複数の担当にまたがる境界で何を共有し、どう変更を扱うかを考える。これらの資料から Plumbline の事前設計の粒度が一意に決まるわけではない。

### 第一プロト前の探索と段階的な検証

- [Calgary–Cambridge Guide to the Medical Interview](https://cumming.ucalgary.ca/sites/default/files/teams/6/learners%20in%20difficulty/Resources%20for%20PD/The%20Calgary-Cambridge%20Guide%20to%20the%20Medical%20Interview.pdf) — 自由な語りから具体的な確認に移り、聞き手の解釈を訂正してもらう流れを参照。ソフトウェア要求の聞き取りへの適用は仮説。
- [Rapidly Exploring Application Design Through Speed Dating](https://minlee.net/materials/Publication/2007-Ubicomp-speed_dating.pdf) — 複数の場面を比較し、体験を通じて必要性を探る手法。スワイプ一回で要求を確定できるという根拠にはならない。
- [Preference-based Search using Example-Critiquing with Suggestions](https://arxiv.org/abs/1110.0026) — 例への批評から、まだ表明されていない選好を探る。案の選好と仕様の合意を区別する参考。
- [Four Dark Corners of Requirements Engineering](https://www.pamelazave.com/4dc.pdf) — 仕様と、それが成立する業務・環境の前提を合わせて要求の充足を考える。
- [Validation Obligations](https://arxiv.org/abs/2102.06037) — モデルを具体化する各段階で、形式的な検証と、関係者が求めるものに合うかの確認を組み合わせる提案。Plumbline での実証はこれから行う。

## 1　SysML v2 を発展させる範囲（DISCUSSION002・DISCUSSION003）

| 資料 | 参照する箇所と目的 |
|---|---|
| [OMG SysML 2.0](https://www.omg.org/spec/SysML/2.0) | 規範文書、ライブラリ、機械可読な定義の入口 |
| [Part 1 §7.26 Views and Viewpoints](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=181) | 問い、対象選択、レンダリング、章構成のモデル化 |
| [§7.20–21 Constraints and Requirements](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=161) | 対象、仮定、必須条件、関係者、充足の宣言 |
| [§7.24 Verification Cases](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=173) | 検証対象と要求の対応。実行履歴との結合を別途設計する |
| [§7.27 Metadata](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=189) | 独自の分類を標準の範囲で付与する方法 |
| [OMG KerML](https://www.omg.org/spec/KerML) | SysML の基盤となる型・要素・関係 |
| [Systems Modeling API and Services 1.0](https://www.omg.org/spec/SystemsModelingAPI/1.0) | モデルのプロジェクト、版、要素へのアクセス |
| [SysML v2 Release](https://github.com/Systems-Modeling/SysML-v2-Release) | 配布例、記法入門、モデルライブラリ |
| [Pilot Implementation](https://github.com/Systems-Modeling/SysML-v2-Pilot-Implementation) | 試作での記法読込と可視化。仕様と実装の対応を確認する |

## 2　意思・業務・品質の粒度（DISCUSSION001・DISCUSSION001-SUB001）

- [IPA 要件定義とは](https://dx.ipa.go.jp/youken-teigi) ／ [事業要件と業務要件の整理](https://www.ipa.go.jp/archive/files/000004556.pdf#page=37) ／ [テクニカルプロセス](https://www.ipa.go.jp/publish/qv6pgp000000107j-att/000062659.pdf#page=12) — 従来の要求の範囲と閲覧者の区別。
- [Impact Mapping](https://www.impactmapping.org/drawing.html) — 目的、関係者、期待する変化、成果物をつなぐ。
- [OMG DMN](https://www.omg.org/dmn/index.htm) — 業務判断を決定表で確認する。
- [ISO/IEC 25010 品質モデルの解説](https://iso25000.com/index.php/en/iso-25000-standards/iso-25010?start=3) ／ [SEI Modifiability Tactics](https://www.sei.cmu.edu/library/modifiability-tactics/) — 保守性、モジュール性と結合度の低減を整理する。前者は規格の解説サイト。
- [AWS ADR process](https://docs.aws.amazon.com/prescriptive-guidance/latest/architectural-decision-records/adr-process.html) — 技術的な決定の経緯と置き換えの記録。
- [Understanding Spec-Driven Development](https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html) — Spec-first、Spec-anchored、Spec-as-source の比較と適用上の懸念。

## 3　グラフ、設計書生成、構造の乖離（DISCUSSION003・DISCUSSION004・DISCUSSION004-SUB001）

- [Murphy, Notkin, Sullivan — Software Reflexion Models](https://www.cs.ubc.ca/~murphy/papers/rm/fse95.html) — 設計、実装、両者の対応を分け、構造の違いを抽出する先例。
- [Structurizr](https://docs.structurizr.com/) ／ [Expressions](https://docs.structurizr.com/dsl/expressions) ／ [Filtered View](https://docs.structurizr.com/dsl/cookbook/filtered-view/) — 同一モデルを複数の図へ展開する。
- [LikeC4 View predicates](https://likec4.dev/dsl/views/predicates/) — 表示要素と関係の選択方法。
- [StrictDoc Traceability](https://strictdoc.readthedocs.io/en/latest/latest/docs/strictdoc_01_user_guide.sdoc-TRACE.html) — 要求とコードのどちらに参照情報を置くか。
- [jQAssistant](https://jqassistant.github.io/jqassistant/current/) ／ [Cypher](https://neo4j.com/docs/cypher-manual/current/introduction/cypher-overview/) — 構造抽出、グラフの問い合わせ、制約とレポート。
- [ArchUnit](https://www.archunit.org/userguide/html/000_Index.html) — コード上の依存や境界を機械的に検査する例。

## 4　形式表現、操作例と実装検証（DISCUSSION004・DISCUSSION002-SUB001・DISCUSSION003-SUB002）

- [NASA FRET](https://nari.arc.nasa.gov/sws-tc4-capabilities/capability/fret/) ／ [NASA Software Catalog](https://software.nasa.gov/software/ARC-18066-1) — 同一要求を構造化言語、論理、図、シミュレーションで確認する。
- [Catala](https://book.catala-lang.org/) ／ [Literate programming](https://book.catala-lang.org/en/5-1-literate-programming.html) — 原文と形式記述を対応させる。完全形式化を検討する際の比較対象。
- [Lean](https://lean-lang.org/) ／ [Lean リファレンス](https://lean-lang.org/doc/reference/latest/Tactic-Proofs/Tactic-Reference/) — 証明とプログラム仕様。
- [AWS Lean Into Verified Software Development](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/) ／ [Cedar の検証方法](https://docs.cedarpolicy.com/other/security.html) — モデル上の証明と本番実装の差分テストの境界。
- [Amazon S3 の事例](https://aws.amazon.com/blogs/storage/how-automated-reasoning-helps-us-innovate-at-s3-scale/) — 仕様と実装を合わせて維持する方法と検証コスト。
- [Specification by Example](https://martinfowler.com/bliki/SpecificationByExample.html) — 具体例を合意と検証の両方に使う方法。

## 5　Agent と人間の理解（DISCUSSION005・DISCUSSION005-SUB001・DISCUSSION001-SUB002）

- [OpenAI Harness Engineering](https://openai.com/index/harness-engineering/) — 短い案内から必要な知識を読む構成。個別チームの経験報告。
- [Aider Repository Map](https://aider.chat/docs/repomap.html) — 依存グラフで関連情報を選び、トークン予算に収める。
- [Evaluating AGENTS.md](https://arxiv.org/abs/2602.11988) — 指示ファイルの効果と推論費用。情報を増やせば改善するとは限らない。
- [SWE-CC](https://arxiv.org/abs/2610.06193) — 500 タスクで報告された 43.1% は適用対象のプロジェクト規則の違反割合。一般的な設計乖離率に転用できない。
- [SpecGuardBench](https://arxiv.org/abs/2610.16870) — 291 タスクで検証環境の仕様への忠実さを評価。参照実装に過度に合わせたテストを考える材料。
- [The Comprehension Gap](https://arxiv.org/abs/2611.24216) — 理解課題の所要時間と変更検出を比較した実験。開発者の説明能力を測る設計の参考。
- [Rasoi](https://arxiv.org/abs/2611.16293) — 12 人・1 週間の視覚的構造差分の検討。長期運用での効果は別途測る。

arXiv の資料は研究報告として扱う。プロジェクト規則の違反、テストの忠実さ、開発者の理解は異なる指標で、数値を相互に置き換えない。

## 6　論点 ID の付け方

- [OMG SysML 2.0 Part 1 の要素識別と短縮名](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=49) — 不変の element ID と人が参照する名前を区別する。論点の表示 ID を将来のグラフの内部キーと混同しない。
- [StrictDoc User Guide](https://strictdoc.readthedocs.io/en/latest/latest/docs/strictdoc_01_user_guide.sdoc.html) — UID の接頭辞・連番例、機械的に追跡する MID との使い分け。
- [GitHub Docs のサブ Issue](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/browsing-sub-issues) — 親から子、子から親へたどれる階層の参考。

`DISCUSSION001-SUB001` は Plumbline で論点の種別と所属を読めるようにする命名規則。各標準・製品で義務付けられた書式ではない。

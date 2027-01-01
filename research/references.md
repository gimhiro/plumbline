# 参考資料

[全体](../README.md) ・ [DISC-1 整合性保証の事例調査](DISC-1-consistency-cases.md) ・ [DISC-2 ビューの自動生成の事例調査](DISC-2-view-generation-cases.md)

[概念設計](../concept/README.md) の背景に関する資料と、実装可能性を検証する資料を区別して整理した。標準で定義されている内容・実装例・経験報告・研究結果は区別する。リンク先の配布物は更新されるため、検証時に使用版を記録する。

## 概念設計に関する資料

- [IPA ユーザのための要件定義ガイド 第2版](https://www.ipa.go.jp/archive/digital/iot-en-ci/jyouryuu/youkenteigi20190912.html) — [業務フローと例外](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=399) と [個々の業務処理の詳細](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=406) を区別する方法を確認する。範囲・抽出条件・詳細度を検討する際に参照する。
- [ISO/IEC/IEEE 42010:2022 公開概要](https://www.iso.org/standard/74393.html) — アーキテクチャ記述・ビューポイント・記述に使用する手法やツールの関係を検討する。Plumbline の標準の構成は規格への適合を主張しない。

### 共通内部表現の十分性と正規化

- [NASA Software Engineering Handbook, Ver D — Bidirectional Traceability](https://swehb.nasa.gov/spaces/SWEHBVD/pages/102695427/SWE-052%2B-%2BBidirectional%2BTraceability) — 一つの要求に複数の設計や試験が対応する場合と、由来の分からない設計を発見した場合の扱いを参照する。
- [W3C PROV-DM, §5.2](https://www.w3.org/TR/prov-dm/) — [DISC-3 共通内部表現の単位と対応付け](../discussions/3-internal-representation/DISC-3-representation-units.md#変更後の再照合の範囲)で版の改訂と判定に使用した入力をたどる際の参考にした。

- [Nash, Segoufin, Vianu (2010) — Views and Queries: Determinacy and Rewriting](https://dbucsd.github.io/paperpdfs/2010_3.pdf) — 与えられた情報から問い合わせの答えが一意に定まるかと、その答えを特定の言語で計算できるかを区別する。情報を除外して差の有無を確認する方法の参考文献である。論文のデータベースビューと Plumbline のロール別ビューは対象が異なる。
- [Clifton — Normalization](https://www.cs.purdue.edu/homes/clifton/cs348/Normalization.pdf) — 冗長な更新、情報を失わない分解、依存関係の保存を検討する資料である。要求と観測の独立性や意思決定の由来を識別する方法は Plumbline 側の課題である。

### ビューの定義

[ビュー生成の方法](../concept/4-view-generation/README.md)でビューの定義と個別のビューを区別する際に参照した。

- [ISO/IEC/IEEE 42010:2022 の公開抜粋、3.7・3.8](https://cdn.standards.iteh.ai/samples/74393/fc7b7f103d8446a4b87a3261e31370d3/ISO-IEC-IEEE-42010-2022.pdf#page=10) — 関心を扱うためのビューを作成し、解釈し、利用する規則と、個別のビューを区別する定義を参照する。

### 文書の粒度と記載内容

[標準の 4 つの粒度](../concept/4-view-generation/documents.md#標準の-4-つの粒度)の記載内容と境目を決める際に参照した。

- [IPA 共通フレーム 2013 第3部の構成](https://www.ipa.go.jp/publish/qv6pgp000000107j-att/000062659.pdf#page=1) — 要件定義、システムとソフトウェアの要件定義・方式設計、ソフトウェア詳細設計を分ける区分を参照する。書籍の本文は確認できていない。
- [IPA ユーザのための要件定義ガイド 第2版 付録1](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=485) ／ [付録2](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=488) — 業務・システム・ソフトウェアの要件定義の目的と、基本設計を要件定義に対応させる例を参照する。
- [IPA ソフトウェア開発分析データ集 2020 表 A5-1-1](https://www.ipa.go.jp/digital/software-survey/metrics/ug65p90000001iu7-att/000085879.pdf#page=193) — 基本設計を方式設計に対応させる例を参照する。共通フレーム 2007 との対応表である。
- [IPA モデル契約におけるフェーズの分類と契約類型](https://www.ipa.go.jp/digital/model/ug65p90000001ljh-att/20250424-kouen.pdf#page=60) — 外部設計と内部設計の呼び方を参照する。
- デジタル庁 標準ガイドライン実践ガイドブックの[第3編第5章 要件定義の全体像](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/e2a06143-ed29-4f1d-9c31-0f06fca67afc/ae9a37b7/20250619_resources_standard_guidelines_guideline_05.pdf#page=196) ／ [第3編第7章 表 7-5](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/e2a06143-ed29-4f1d-9c31-0f06fca67afc/ae9a37b7/20250619_resources_standard_guidelines_guideline_05.pdf#page=321) — 業務要件・機能要件・非機能要件の区分と、基本設計書の構成例を参照する。
- [ISO/IEC/IEEE 29148:2018 の公開抜粋、第8章・第9章の目次](https://cdn.standards.iteh.ai/samples/72089/d67a2360308046938cad282e229a39ca/ISO-IEC-IEEE-29148-2018.pdf#page=4) — 事業・利害関係者・システム・ソフトウェアの要求仕様の区分と項目を参照する。有料の全文は確認できていない。
- [IEEE Computer Society SWEBOK Guide V4.0 第3章 2節](https://ieeecs-media.computer.org/media/education/swebok/swebok-v4.pdf#page=87) — アーキテクチャ設計・上位設計・詳細設計の区分と、段階の境界が厳密に決まらないという説明を参照する。

### 標準の文書一覧

[標準の文書一覧](document-list.md)の文書名、記載内容、使用する条件を決める際に参照した。粒度と範囲への分類は Plumbline での整理である。

- IPA ユーザのための要件定義ガイド 第2版の[要件定義の主要な作業](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=92) ／ [コード体系定義書](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=451) ／ [CRUD 図](https://www.ipa.go.jp/archive/publish/qv6pgp0000000wrt-att/000079352.pdf#page=455) — 業務フロー、業務用語集、機能一覧、データなどの成果物と記載項目を参照する。
- IPA 機能要件の合意形成ガイドの[画面編](https://www.ipa.go.jp/archive/files/000004521.pdf#page=11) ／ [帳票編](https://www.ipa.go.jp/archive/files/000004505.pdf#page=60) — 画面に関する成果物の目的の違いと、業務フローを基に帳票の漏れを確認する例を参照する。
- [IPA 状態遷移図と状態遷移表の説明](https://www.ipa.go.jp/archive/files/000005148.pdf#page=22) — 図と表で確認しやすい内容の違いを参照する。
- [IPA 非機能要求グレードの対象範囲](https://www.ipa.go.jp/publish/qv6pgp000000a6t8-att/000085749.pdf#page=70) — システム基盤に関する非機能要求の分類と、対象外の品質を参照する。
- デジタル庁 標準ガイドライン実践ガイドブックの[試験と設計成果物の対応](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/e2a06143-ed29-4f1d-9c31-0f06fca67afc/ae9a37b7/20250619_resources_standard_guidelines_guideline_05.pdf#page=335) ／ [移行の種類](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/e2a06143-ed29-4f1d-9c31-0f06fca67afc/ae9a37b7/20250619_resources_standard_guidelines_guideline_05.pdf#page=359) ／ [マニュアルの違い](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/e2a06143-ed29-4f1d-9c31-0f06fca67afc/ae9a37b7/20250619_resources_standard_guidelines_guideline_05.pdf#page=365) — 試験の段階ごとの確認観点、移行の区分、業務マニュアルと操作マニュアルの対象を参照する。
- [JSTQB Foundation Level シラバス 1.4.3](https://www.jstqb.jp/dl/JSTQB-SyllabusFoundation_VersionV40.J02.pdf#page=21) — 試験の活動ごとの成果物を参照する。
- arc42 の[実行時の振る舞い](https://docs.arc42.org/section-6/) ／ [配置](https://docs.arc42.org/section-7/) ／ [共通事項](https://docs.arc42.org/section-8/) — 構成要素の連携、実行環境への配置、共通の規則を分けて説明する構成を参照する。
- [OWASP Threat Modeling Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html) — 脅威モデルで扱うデータの流れと信頼の境界を参照する。
- GOV.UK Service Manual の[ユーザーストーリー](https://www.gov.uk/service-manual/agile-delivery/writing-user-stories) ／ [利用体験の流れ図](https://www.gov.uk/service-manual/user-research/creating-an-experience-map) — 受入条件の使い方と、利用者の行動・考え・感情を時間に沿って示す方法を参照する。
- [Google SRE の提供前の確認表](https://sre.google/sre-book/launch-checklist/) — 容量、障害時の動作、監視などの確認項目を参照する。

### 試作と事前設計

- [GOV.UK Service Manual — Making prototypes](https://www.gov.uk/service-manual/design/making-prototypes) — 早期に複数案を試作する目的と本番での利用を判断する条件を区別して検討する。
- [NASA Systems Engineering Handbook, §6.3 Interface Management](https://www.nasa.gov/wp-content/uploads/2018/09/nasa_systems_engineering_handbook_0.pdf#page=145) — 複数の担当に関係する境界で共有する情報と変更の扱いを検討する。これらの資料だけでは Plumbline の事前設計の粒度は一意に定まらない。

### 第一プロト前の探索と段階的な検証

- [Calgary–Cambridge Guide to the Medical Interview](https://cumming.ucalgary.ca/sites/default/files/teams/6/learners%20in%20difficulty/Resources%20for%20PD/The%20Calgary-Cambridge%20Guide%20to%20the%20Medical%20Interview.pdf) — 自由な発言から具体的な確認に移行し、質問者の解釈に対する訂正を受ける手順を参照する。ソフトウェア要求の確認への適用は仮説である。
- [Rapidly Exploring Application Design Through Speed Dating](https://minlee.net/materials/Publication/2007-Ubicomp-speed_dating.pdf) — 複数の場面を比較し、体験を通じて必要性を探索する手法である。一回のスワイプで要求を確定できるという根拠にはならない。
- [Preference-based Search using Example-Critiquing with Suggestions](https://arxiv.org/abs/1110.0026) — 例への批評から未表明の選好を探索する。案の選好と仕様の合意を区別する際に参照する。
- [Four Dark Corners of Requirements Engineering](https://www.pamelazave.com/4dc.pdf) — 仕様とその成立に必要な業務・環境の前提を統合して要求の充足を検討する。
- [Validation Obligations](https://arxiv.org/abs/2102.06037) — モデルを具体化する各段階で、形式的な検証と、関係者の要求に対する適合性の確認を併用する提案である。Plumbline での実証は未実施である。

## 1　SysML v2 の拡張範囲

次の表は、SysML v2 の拡張範囲を検討する際に参照する資料と、その参照箇所と目的を示す。

| 資料 | 参照箇所と目的 |
|---|---|
| [OMG SysML 2.0](https://www.omg.org/spec/SysML/2.0) | 規範文書、ライブラリ、機械可読な定義の一覧 |
| [Part 1 §7.26 Views and Viewpoints](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=181) | 質問、対象の選択、レンダリング、章構成のモデル化 |
| [§7.20–21 Constraints and Requirements](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=161) | 対象、仮定、必須条件、関係者、充足の宣言 |
| [§7.24 Verification Cases](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=173) | 検証対象と要求の対応。実行履歴との結合は別途設計が必要 |
| [§7.27 Metadata](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=189) | 独自の分類を標準の範囲で付与する方法 |
| [OMG KerML](https://www.omg.org/spec/KerML) | SysML の基盤となる型・要素・関係 |
| [Systems Modeling API and Services 1.0](https://www.omg.org/spec/SystemsModelingAPI/1.0) | モデルのプロジェクト、版、要素へのアクセス |
| [SysML v2 Release](https://github.com/Systems-Modeling/SysML-v2-Release) | 配布例、記法入門、モデルライブラリ |
| [Pilot Implementation](https://github.com/Systems-Modeling/SysML-v2-Pilot-Implementation) | 試作での記法の入力と可視化、仕様と実装の対応の確認 |

## 2　意思・業務・品質の粒度

- [IPA 要件定義とは](https://dx.ipa.go.jp/youken-teigi) ／ [事業要件と業務要件の整理](https://www.ipa.go.jp/archive/files/000004556.pdf#page=37) ／ [テクニカルプロセス](https://www.ipa.go.jp/publish/qv6pgp000000107j-att/000062659.pdf#page=12) — 従来の要求の範囲と閲覧者の区別を確認する。
- [Impact Mapping](https://www.impactmapping.org/drawing.html) — 目的・関係者・期待する変化・成果物の関係を整理する。
- [OMG DMN](https://www.omg.org/dmn/index.htm) — 業務判断を決定表で確認する。
- [ISO/IEC 25010 品質モデルの解説](https://iso25000.com/index.php/en/iso-25000-standards/iso-25010?start=3) ／ [SEI Modifiability Tactics](https://www.sei.cmu.edu/library/modifiability-tactics/) — 保守性・モジュール性・結合度の低減の関係を整理する。前者は規格の解説サイトである。
- [AWS ADR process](https://docs.aws.amazon.com/prescriptive-guidance/latest/architectural-decision-records/adr-process.html) — 技術的な決定の経緯と変更を記録する方法を確認する。
- [Understanding Spec-Driven Development](https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html) — Spec-first・Spec-anchored・Spec-as-source の比較と適用上の懸念を確認する。

## 3　グラフ・設計書生成・構造の乖離

- [Murphy, Notkin, Sullivan — Software Reflexion Models](https://www.cs.ubc.ca/~murphy/papers/rm/fse95.html) ／ [論文](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf) — 設計・実装・両者の対応を分離し、構造の違いを抽出した先行研究である。
- [Structurizr](https://docs.structurizr.com/) ／ [Expressions](https://docs.structurizr.com/dsl/expressions) ／ [Filtered View](https://docs.structurizr.com/dsl/cookbook/filtered-view/) — 同一モデルから複数の図を生成する方法を確認する。
- [LikeC4 View predicates](https://likec4.dev/dsl/views/predicates/) — 表示する要素と関係の選択方法を確認する。
- [StrictDoc Traceability](https://strictdoc.readthedocs.io/en/latest/latest/docs/strictdoc_01_user_guide.sdoc-TRACE.html) — 参照情報を要求とコードのどちらに記録するかを検討する。
- [jQAssistant](https://jqassistant.github.io/jqassistant/current/) ／ [Cypher](https://neo4j.com/docs/cypher-manual/current/introduction/cypher-overview/) — 構造を抽出し、グラフを検索し、制約を検査し、レポートを出力する方法を確認する。
- [ArchUnit](https://www.archunit.org/userguide/html/000_Index.html) — コード上の依存や境界を機械的に検査する例である。
- [Spring Modulith — Verification](https://docs.spring.io/spring-modulith/reference/verification.html) — コードから作成したモジュールのモデルで循環と依存の違反を検査する例である。

### ビューの自動生成の事例

[DISC-2 ビューの自動生成の事例調査](DISC-2-view-generation-cases.md)で調査した事例の主な出典である。個別の出典は事例調査の文書に記載した。

規則による生成に関する資料は以下である。

- [Structurizr DSL の仕様](https://docs.structurizr.com/dsl/language) — 一つのモデルから範囲の異なる構成図を生成する方法を確認する。
- [M2Doc リファレンス](https://www.m2doc.org/ref-doc/nightly/index.html) ／ [Capella 向けチュートリアル](https://www.m2doc.org/capella/) — モデルとテンプレートから Word の仕様書を生成する方法を確認する。
- [NASA FRET の意味の表示](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/semantics/semanticsOverview.md) — 制限付き英語の要求から説明文・図・論理式を生成する方法を確認する。
- [Fern の文書サイトの仕組み](https://buildwithfern.com/learn/docs/getting-started/how-it-works) ／ [SDK の仕組み](https://buildwithfern.com/learn/sdks/current/overview/how-it-works) — API 定義から生成する部分と人が記述する部分の分担を確認する。
- [Spring Modulith の文書生成](https://docs.spring.io/spring-modulith/reference/documentation.html) — Java のコードから構成図と一覧表を生成する方法を確認する。

AI による生成と正確さの確認に関する資料は以下である。

- [CodeWiki](https://arxiv.org/abs/2510.24428) — コードの解析結果から AI がリポジトリ全体の文書を記述する方法と、公式文書に基づく評価方法を確認する。
- [DocAgent](https://arxiv.org/abs/2504.08725) — 依存関係の順にコードの説明を記述する方法と、説明に含まれる要素の実在を確認する方法を参照する。
- [Identifying Inaccurate Descriptions in LLM-generated Code Comments via Test Execution](https://arxiv.org/abs/2406.14836) — AI が生成した説明の誤りの割合と、説明から作成したテストで誤りを検出する方法を確認する。
- [On the Viability of Requirements Generation From Code](https://arxiv.org/abs/2606.25550) — コードから生成した要求が実装と一致するかを人が判定した結果を確認する。対象は 2 件のソフトウェアである。
- [ReqGenX](https://arxiv.org/abs/2607.16564) — 要求仕様書を分解して再構成する過程で、根拠のない記述と失われた情報を分けて測定する方法を確認する。
- [LACY](https://arxiv.org/abs/2603.25391) — AI の下書きを専門家が修正した学習資料と、AI だけで作成した学習資料の比較を確認する。学習者は 5 人である。
- 開発コンテキストの評価は「5　AI Agent と人間の理解」の Evaluating AGENTS.md を参照する。

## 4　形式表現・操作例・実装検証

- [NASA FRET](https://nari.arc.nasa.gov/sws-tc4-capabilities/capability/fret/) ／ [NASA Software Catalog](https://software.nasa.gov/software/ARC-18066-1) — 同一要求を構造化言語・論理・図・シミュレーションで確認する。
- [Catala](https://book.catala-lang.org/) ／ [Literate programming](https://book.catala-lang.org/en/5-1-literate-programming.html) — 原文と形式記述を対応させる方法を確認する。完全形式化を検討する際の比較対象とする。
- [Lean](https://lean-lang.org/) ／ [Lean リファレンス](https://lean-lang.org/doc/reference/latest/Tactic-Proofs/Tactic-Reference/) — 証明とプログラム仕様の記述方法を確認する。
- [AWS Lean Into Verified Software Development](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/) ／ [Cedar の検証方法](https://docs.cedarpolicy.com/other/security.html) — モデル上の証明と本番実装の差分テストの境界を確認する。
- [Amazon S3 の事例](https://aws.amazon.com/blogs/storage/how-automated-reasoning-helps-us-innovate-at-s3-scale/) — 仕様と実装を同時に維持する方法と検証コストを確認する。
- [Using Lightweight Formal Methods to Validate a Key-Value Storage Node in Amazon S3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf) — ShardStore の参照モデルと実装を比較する方法、検証の規模、見逃しを確認する。
- [How We Built Cedar: A Verification-Guided Approach](https://arxiv.org/abs/2407.01688) — モデルの証明と差分テストで検出された不具合と見逃しを確認する。
- [Schemathesis — Checks](https://schemathesis.readthedocs.io/en/stable/reference/checks/) ／ [論文](https://arxiv.org/abs/2112.10328) — API 定義から作成したテストで検出できる違いと、定義に記述できない制約を確認する。
- [Specification by Example](https://martinfowler.com/bliki/SpecificationByExample.html) — 具体例を合意と検証の両方に使用する方法を確認する。

### LLM による要求や文書とコードの照合

- [Industrial Deployment of an AI Multi-Agent System for Requirements-Driven Code Verification](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf) — チケットの受け入れ条件とコードを照合する ARC-V の運用報告である。79% という値の説明が論文の中で一致しない。
- [LLM-Based Static Verification of Code Against Natural-Language Requirements](https://arxiv.org/abs/2605.17926) — 要求から規則を抽出してコードと照合する実務の報告である。見逃しは測定していない。
- [CASCADE](https://arxiv.org/abs/2604.19400) — 文書から生成したテストで不一致を検出する研究である。適合率と再現率を確認する。
- [Uncovering Systematic Failures of LLMs in Verifying Code Against Natural Language Specifications](https://arxiv.org/abs/2508.12358) — 正しいコードを LLM が要求に合わないと判定する割合を測定した研究である。

## 5　AI Agent と人間の理解

- [OpenAI Harness Engineering](https://openai.com/index/harness-engineering/) — 短い案内文から必要な知識を参照する構成を確認する。個別チームの経験報告である。
- [Aider Repository Map](https://aider.chat/docs/repomap.html) — 依存グラフで関連情報を選択し、トークン数を予算内に制限する方法を確認する。
- [Evaluating AGENTS.md](https://arxiv.org/abs/2602.11988) — 指示ファイルの効果と推論費用を確認する。情報量を増やしても改善するとは限らない。
- [SWE-CC](https://arxiv.org/abs/2610.06193) — 500 タスクで報告された 43.1% は、適用対象のプロジェクト規則に対する違反割合である。一般的な設計乖離率には転用できない。
- [SpecGuardBench](https://arxiv.org/abs/2610.16870) — 291 タスクで検証環境の仕様に対する忠実さを評価している。参照実装に過度に適合したテストの問題を検討する際に参照する。
- [The Comprehension Gap](https://arxiv.org/abs/2611.24216) — 理解課題の所要時間と変更検出を比較した実験である。開発者の説明能力を測定する実験の設計時に参照する。
- [Rasoi](https://arxiv.org/abs/2611.16293) — 12 人が参加した 1 週間の実験で視覚的な構造差分を検討している。長期運用での効果は別途測定が必要である。

arXiv の資料は研究報告として扱う。プロジェクト規則の違反・テストの忠実さ・開発者の理解は異なる指標であり、数値を相互に転用しない。

## 6　論点 ID の命名規則

- [OMG SysML 2.0 Part 1 の要素識別と短縮名](https://www.omg.org/spec/SysML/2.0/Language/PDF#page=49) — 不変の element ID と人が参照する名称を区別する。論点の表示 ID と将来のグラフの内部キーも区別する。
- [StrictDoc User Guide](https://strictdoc.readthedocs.io/en/latest/latest/docs/strictdoc_01_user_guide.sdoc.html) — UID の接頭辞と連番の例、機械的な追跡に使用する MID との用途の違いを確認する。
- [GitHub Docs のサブ Issue](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/browsing-sub-issues) — 親子間を双方向に参照できる階層の例である。

`DISC-1` の形式は Plumbline で論点を識別するための[命名規則](../AGENTS.md#id-の規則)である。この書式は各標準・製品の必須要件に含まれない。

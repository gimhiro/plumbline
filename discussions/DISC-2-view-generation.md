# DISC-2 ビューの自動生成

[議論の現状](../REVIEW.md) ・ [概念モデルと用語](../concept/model.md) ・ [DISC-1 整合性保証](DISC-1-consistency.md)

大課題「④ ビュー生成」に属する論点である。

## 問い

**必要な情報がすべて形式化された内部表現として存在すると仮定した場合、各種ビューをどこまで自動生成できるか。**

内部表現の構築方法と情報の取得コストは、この論点の対象に含めない。

## 対象とするビュー

- 業務要件定義書
- 詳細設計書
- 学習資料
- AI 向けの開発コンテキスト

## 既存の事例

2026-12-30 に公式資料と公開ソースを確認した。ツールの実行はしていない。

- 出典のリンクを付けた記述は資料に書かれている内容である。
- **推測**と書いた記述は担当の解釈であり、資料には書かれていない。
- 「記載なし」は確認した資料に見つからなかったことを示す。機能が存在しないことの証明にはならない。

| 事例 | 内容 |
|---|---|
| Structurizr | 人が DSL で書いた一つのモデルから、範囲の異なる複数の構成図を生成する |
| Capella + M2Doc | Capella のモデルから、文書ごとに用意した Word テンプレートでシステム仕様書や論理仕様書を生成する |
| NASA FRET | 制限付き英語で書いた一つの要求から、自然言語の説明・時相論理の式・図を生成する。論理式はシミュレーションとテスト生成にも使う |
| Fern | 一つの API 定義から API リファレンス・SDK・AI 向け MCP サーバーを生成する。ガイドやチュートリアルは API 定義と別の Markdown から作る |
| Spring Modulith | Java のコードから得たモジュールのモデルから、構成図と表形式の設計資料を生成する。制約の検証にも使うため DISC-1 整合性保証にも関係する |

### Structurizr

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | システム全体・システムコンテキスト・コンテナ・コンポーネント・動的・配置などの図（[DSL の仕様](https://docs.structurizr.com/dsl/language)）。PlantUML や Mermaid にも出力できる（[AI での利用](https://docs.structurizr.com/ai)） |
| 人がモデルに書く情報 | 人・システム・コンテナ・コンポーネントと関係、それぞれの説明と技術（[DSL の仕様](https://docs.structurizr.com/dsl/language)）。動的ビューには機能ごとの呼び出し順も書く（[動的ビュー](https://docs.structurizr.com/dsl/cookbook/dynamic-view/)） |
| 規則だけで生成する部分 | ビューの定義がない場合の既定のビュー、指定した範囲の要素と関係の抽出、自動配置（[DSL の仕様](https://docs.structurizr.com/dsl/language)）。Java のコードからコンポーネントを検出する機能もある（[Component finder](https://docs.structurizr.com/java/component)） |
| 人がテンプレートや文章を書く部分 | ビューごとの対象範囲と表示形式（[DSL の仕様](https://docs.structurizr.com/dsl/language)）。説明文書は Markdown か AsciiDoc で書いて取り込む（[文書の取り込み](https://docs.structurizr.com/dsl/docs)）。設計判断の記録も Markdown などで書いて取り込む（[ADR の取り込み](https://docs.structurizr.com/dsl/adrs)） |
| 生成できないもの | すべてのコードに使える汎用のコンポーネント検出規則は作れないとされ、規則の定義にはコードの知識が必要になる（[Component finder の考え方](https://docs.structurizr.com/java/component/introduction)）。クラス図などの詳細図は外部で作った画像を取り込む例が示されている（[画像ビュー](https://docs.structurizr.com/dsl/cookbook/image-view/)）。モデルから説明文書の本文を生成する機能は記載なし |

説明や技術の未記入は[検査機能](https://docs.structurizr.com/workspaces/inspections)で検出できる。**推測**: 検出できるのは欠落であり、書かれた説明が正しいかは判定できない。

### Capella + M2Doc

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | Word 文書（[M2Doc リファレンス](https://www.m2doc.org/ref-doc/nightly/index.html)）。公式の例にはシステム全体の仕様書と論理仕様書の 2 種類がある（[Capella 向けチュートリアル](https://www.m2doc.org/capella/)）。Capella 自体は業務活動・データフロー・構成・シーケンス・状態などの図を扱う（[Capella の機能](https://mbse-capella.org/features.html)） |
| 人がモデルに書く情報 | 任務・能力・機能・コンポーネント・インターフェース・データ構造・状態と、それらの割り当て。各要素の説明文と図も使う（[システム仕様書のテンプレート](https://github.com/ObeoNetwork/Capella-Extensions/raw/master/tests/org.obeonetwork.capella.m2doc.aql.queries.tests/resources/IFE/SA-Complete/SA-Complete-template.docx)、[論理仕様書のテンプレート](https://github.com/ObeoNetwork/Capella-Extensions/raw/master/tests/org.obeonetwork.capella.m2doc.aql.queries.tests/resources/IFE/LA-Complete/LA-Complete-template.docx)） |
| 規則だけで生成する部分 | テンプレートに書かれた問い合わせ・条件分岐・繰り返しの評価と、結果の差し込み（[M2Doc リファレンス](https://www.m2doc.org/ref-doc/nightly/index.html)） |
| 人がテンプレートや文章を書く部分 | 章構成・見出し・書式・固定文・問い合わせ式。固定文はそのまま出力される。生成後の文書に人が追記し、再生成後も残す領域も指定できる（[M2Doc リファレンス](https://www.m2doc.org/ref-doc/nightly/index.html)） |
| 生成できないもの | 要素の説明文が空の場合、公式のシステム仕様書のテンプレートは「No description」と出力する（[テンプレート](https://github.com/ObeoNetwork/Capella-Extensions/raw/master/tests/org.obeonetwork.capella.m2doc.aql.queries.tests/resources/IFE/SA-Complete/SA-Complete-template.docx)）。説明文を補う機能は記載なし |

公式の[システム仕様書の生成例](https://github.com/ObeoNetwork/Capella-Extensions/raw/master/tests/org.obeonetwork.capella.m2doc.aql.queries.tests/resources/IFE/SA-Complete/SA-Complete-expected-generation.docx)には、モデルの読み方や設計の狙いを説明する文章がある。テンプレートでは、この箇所はモデルの説明文を差し込む式になっている。**推測**: 読み物になる文章は規則で作られたものでなく、人がモデルに書いた文章の転記である。

### NASA FRET

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | 要求の意味を説明する英文と図、有限・過去・確率の時相論理式（[意味の表示](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/semantics/semanticsOverview.md)）。CoCoSpec・Copilot・R2U2 向けの検証用コード（[分析ツールへの出力](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/ExportingForAnalysis/analysis.md)）。テストケース（[テスト生成](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/exports/testgenManual.md)）。要求一覧の JSON と Markdown（[エクスポート](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/user-interface/exportImport/export.md)） |
| 人がモデルに書く情報 | FRETish という制限付き英語の要求文。対象・shall・応答は必須で、範囲・条件・時期・確率は任意（[要求の書き方](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/user-interface/writingReqs.md)）。要求 ID のほか、親の要求と理由も任意で書ける（[チュートリアル](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/user-interface/tutorial.md)） |
| 規則だけで生成する部分 | 範囲・条件・確率・時期・応答の組み合わせごとに用意されたテンプレートによる、説明と論理式の生成（[意味の表示](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/semantics/semanticsOverview.md)） |
| 人がテンプレートや文章を書く部分 | 要求文と理由。要求文のひな形は利用者が追加できる（[ひな形の作成](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/creatingTemplates/createTemplate.md)）。CoCoSpec と R2U2 への出力には変数の型と種別の入力も必要（[分析ツールへの出力](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/ExportingForAnalysis/analysis.md)） |
| 生成できないもの | 引用符で囲んだ自由な自然言語も登録できるが、形式化されない（[チュートリアル](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/user-interface/tutorial.md)）。章立てのある仕様書の生成は記載なし |

[シミュレーター](https://github.com/NASA-SW-VnV/fret/blob/master/fret-electron/docs/_media/UsingTheSimulator/ltlsim.md)では変数の時系列を人が変更し、要求の成否を確認する。**推測**: 5 事例のうち、要求の意味を保ったまま表現を変える点では最も DISC-2 ビューの自動生成の問いに近い。対象は一文単位の要求であり、文書全体の構成は扱わない。

### Fern

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | API リファレンス（[REST の場合](https://buildwithfern.com/learn/docs/api-references/generate-api-ref)）、複数言語の SDK（[SDK の仕組み](https://buildwithfern.com/learn/sdks/current/overview/how-it-works)）、API の操作をツールにした MCP サーバー（[MCP Generator](https://buildwithfern.com/learn/mcp-generator/get-started/overview)）。文書サイトからは AI 向けの索引 [`llms.txt`](https://buildwithfern.com/learn/docs/ai-features/llms-txt) と、文書を検索する別の [MCP サーバー](https://buildwithfern.com/learn/docs/ai-features/mcp-server)も生成する |
| 人がモデルに書く情報 | OpenAPI などの API 定義。MCP のツールの説明には操作の `summary` と `description` を使う（[MCP サーバーの設定](https://buildwithfern.com/learn/mcp-generator/get-started/configure)） |
| 規則だけで生成する部分 | エンドポイント・型・コード例の表示（[REST の場合](https://buildwithfern.com/learn/docs/api-references/generate-api-ref)）、SDK のモデルとクライアント（[SDK の仕組み](https://buildwithfern.com/learn/sdks/current/overview/how-it-works)）、操作からツールへの変換（[MCP サーバーの設定](https://buildwithfern.com/learn/mcp-generator/get-started/configure)） |
| 人がテンプレートや文章を書く部分 | ガイドやチュートリアルの Markdown とサイトの構成（[文書サイトの仕組み](https://buildwithfern.com/learn/docs/getting-started/how-it-works)）。SDK には独自のコードを追加できる（[独自コード](https://buildwithfern.com/learn/sdks/current/overview/custom-code)） |
| 生成できないもの | 本文に JSON を使えない操作などは MCP のツールにできず、警告を出して除外する（[MCP サーバーの設定](https://buildwithfern.com/learn/mcp-generator/get-started/configure)）。API 定義だけからガイドを規則で生成する機能は記載なし |

規則による生成とは別に、AI を使う機能がある。リクエストとレスポンスの例は既定で [AI が生成](https://buildwithfern.com/learn/docs/ai-features/ai-examples)し、人が書いた例を優先する。[Fern Clerk](https://buildwithfern.com/learn/docs/ai-features/fern-clerk) は AI がコードからガイドの初版を書き、以後の変更を PR で提案する。

### Spring Modulith

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | モジュール間の関係を示す C4 か UML のコンポーネント図、モジュールごとの一覧表である Application Module Canvas、両者をまとめた AsciiDoc 文書（[文書生成](https://docs.spring.io/spring-modulith/reference/documentation.html)）。モジュール情報の JSON も出力できる（[`Documenter` のソース](https://github.com/spring-projects/spring-modulith/blob/9115f1d89ff292f97c2d5db7f771d3611af9834b/spring-modulith-docs/src/main/java/org/springframework/modulith/docs/Documenter.java)） |
| 人がモデルに書く情報 | 図のための専用モデルは書かず、Java のパッケージ構成とコードを使う。許可する依存と公開範囲は注釈で宣言できる（[基本](https://docs.spring.io/spring-modulith/reference/fundamentals.html)）。発行イベントを一覧表に載せるには jMolecules の注釈かインターフェースが必要（[文書生成](https://docs.spring.io/spring-modulith/reference/documentation.html)） |
| 規則だけで生成する部分 | モジュール間の依存、公開された Spring の部品、集約ルート、発行・購読するイベント、設定項目の抽出と表示（[文書生成](https://docs.spring.io/spring-modulith/reference/documentation.html)） |
| 人がテンプレートや文章を書く部分 | 開発者向け文書の本文。生成物はその文書に取り込む断片と位置付けられている（[文書生成](https://docs.spring.io/spring-modulith/reference/documentation.html)）。一覧表の説明欄にはパッケージの説明コメントを使う（[`Asciidoctor` のソース](https://github.com/spring-projects/spring-modulith/blob/9115f1d89ff292f97c2d5db7f771d3611af9834b/spring-modulith-docs/src/main/java/org/springframework/modulith/docs/Asciidoctor.java#L413)） |
| 生成できないもの | 業務要求・設計理由・メソッド内の処理順と条件分岐の出力は記載なし |

**推測**: コードからモデルを得るため、コードにない意図は注釈かコメントで補わない限り出力できない。

## 対象とするビューとの対応

次の表は確認した資料に基づく担当の分類であり、分類そのものは**推測**である。

| 対象とするビュー | 近い出力 | 5 事例で確認できなかった部分 |
|---|---|---|
| 業務要件定義書 | Capella + M2Doc のシステム仕様書は任務・能力・関係者を含む。FRET は個々の要求を扱う | 業務要件定義書としての生成例。人の作業を含む業務フローと業務上の決定理由をまとめた文書 |
| 詳細設計書 | Capella + M2Doc の論理仕様書、Spring Modulith の一覧表、Fern の API リファレンスが構造・インターフェース・データを部分的に扱う | 処理順・条件分岐・データ更新・失敗時の処理をそろえた文書 |
| 学習資料 | Fern は人が書いたチュートリアルを掲載し、Fern Clerk は AI でガイドを書く | モデルから規則だけで生成する例。役割ごとの理解要件に沿った構成 |
| AI 向けの開発コンテキスト | Fern の MCP サーバーと `llms.txt` は API や文書を利用する AI に情報を渡す。Structurizr の [MCP サーバー](https://docs.structurizr.com/ai/mcp)はモデルの検証と図の出力を提供する | 対象システムを変更する AI に要望・制約・委任範囲・再検証手順を渡す例 |

どの事例でも扱っていないのは、業務要件定義書、規則だけで生成する学習資料、変更判断に必要な情報を含む開発コンテキストである。詳細設計書は一部の内容だけを扱う事例がある。

## 未決定の論点

- 対象とするビューのすべてを統一的に生成できるか。実現した事例は確認できていない。
- 生成したビューが内部表現の意味を保っていることをどう確認するか。

## この論点から得るもの

生成に必要な表現能力を明らかにし、共通内部表現の要件に使う。

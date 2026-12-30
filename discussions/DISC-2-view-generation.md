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

## AI が文章を書く事例

2026-12-31 に論文の本文を確認した。ツールの実行と、論文が公開しているデータの再計算はしていない。出典・**推測**・「記載なし」の書き方は「既存の事例」と同じである。測定値は各論文の条件での結果であり、事例の間で比較できない。

| 事例 | 内容 |
|---|---|
| CodeWiki | コードの依存関係を解析し、AI がモジュールごとの説明とリポジトリ全体の概要を書く |
| DocAgent | コードの依存関係の順に、AI が関数・メソッド・クラスの説明を書く |
| ReqGenX | 既存の要求仕様書を一文単位の情報に分解し、出典を保ったまま中間文書と仕様書の下書きを AI が書く研究用の仕組み |
| LACY | 専門家が選んだコードと意図から、AI が新任の開発者向けの学習資料を下書きし、専門家が直す |

### CodeWiki

出典は [CodeWiki の論文 v6](https://arxiv.org/html/2510.24428v6) である。

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | リポジトリ全体の概要、モジュールの説明、使い方、API の仕様、構成図、データフロー図 |
| 人が用意する情報 | ソースコード。評価には開発者が保守している公式文書も使う |
| 規則だけで生成する部分 | 構文解析による関数・クラス・モジュールと依存関係の抽出、入口となる要素の特定 |
| AI が生成する部分 | 末端のモジュールの説明と、下位の説明をまとめた上位の説明。図も AI が作る |
| 生成できないもの | C と C++ の評価は平均 53.24% で、Python・JavaScript・TypeScript の 79.14% より低い。コードから読み取れない設計理由を補う方法は記載なし |

### DocAgent

出典は [DocAgent の論文 v3](https://arxiv.org/html/2504.08725v3) である。

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | Python の関数・メソッド・クラスの説明。概要、引数、戻り値、例外、使用例を含む |
| 人が用意する情報 | ソースコード |
| 規則だけで生成する部分 | 依存関係の抽出と、依存先を先に説明するための処理順の決定。必要な項目がそろっているかの検査 |
| AI が生成する部分 | 必要な情報の判断、説明の文章、文章の見直し |
| 生成できないもの | 静的解析だけを使うため、実行時の動作の理解には限界がある。生成した説明に誤りが残る可能性も論文に書かれている。複数の要素をまとめた設計書の生成は記載なし |

### ReqGenX

出典は [ReqGenX の論文 v1](https://arxiv.org/html/2607.16564v1) である。

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | 業務分析の概要、利用者の調査、ユースケース、品質の制約、受け入れ条件などの中間文書と、ソフトウェア要求仕様書の下書き |
| 人が用意する情報 | 既存のソフトウェア要求仕様書。種類の判定で AI の意見が分かれた情報は人が決める |
| 規則だけで生成する部分 | 章ごとの分割、元の文書・章・情報・生成物を対応させる ID の付与、種類の多数決 |
| AI が生成する部分 | 一文単位の情報への分解、種類の判定、中間文書と仕様書の下書き、品質の採点と書き直し |
| 生成できないもの | 図や表が多い文書は対象から除いている。再構成した仕様書は評価用の下書きであり、実務で使える完成品ではないとされる |

**推測**: 根拠となる情報を小さな単位に分けて ID を付け、そこから文書を作る点で、4 事例のうち共通内部表現からのビュー生成に最も近い。入力は完成した要求仕様書であり、関係者への聞き取りや業務の記録から作る場合の結果は分からない。

### LACY

出典は [LACY の論文 v1](https://arxiv.org/html/2603.25391v1) である。

| 観点 | 確認した内容 |
|---|---|
| 生成できるビュー | コードの該当箇所を順に示しながら説明する学習資料、理解度を確かめる問題、対話形式の音声 |
| 人が用意する情報 | 対象のコードの選択、資料の目的と範囲。専門家の口頭の説明も入力に使える |
| 規則だけで生成する部分 | 集めた情報を決まった形式の指示文に入れる処理と、資料の表示・保存・割り当て |
| AI が生成する部分 | 説明と問題の下書き、音声の台本 |
| 生成できないもの | 設計理由や組織の事情など、コードにない知識は専門家が加える。コードの変更によって資料が古くなる問題が残る |

家電メーカーの業務システムを使い、学習者 5 人で比較した。問題の正答率は、専門家が直した資料で 83%、AI だけで作った資料で 57% だった。専門家が学習者の説明を採点した結果は 79% と 76.8% で、差は小さい。資料を作った専門家は 1 人である。

### 正確さの確認方法

| 確認方法 | 測定結果 | 確認できないこと |
|---|---|---|
| 説明に出てくるコード要素の名前を、解析した依存関係と照合する（[DocAgent](https://arxiv.org/html/2504.08725v3)） | 実在した割合は、GPT-4o mini を使った DocAgent で 95.74%、同じモデルにコードだけを渡した場合で 61.10% | **推測**: 名前が実在しても、動作の説明が正しいとは限らない |
| 公式文書から作った評価項目を満たすかを、複数の AI が判定する（[CodeWiki](https://arxiv.org/html/2510.24428v6)） | 7 リポジトリの平均で 68.79% | 評価項目は人が網羅的に確認していない。**推測**: 公式文書の内容を含むかの評価であり、余分に書かれた誤りは点数に表れない可能性がある |
| 説明から AI がテストを作り、実行結果で説明の誤りを見つける（[文書検査の研究](https://arxiv.org/html/2406.14836v1)） | 動作の誤りを含む説明を見分ける性能は ROC-AUC で最大 0.67。0.5 が無作為な判定に当たる | 意図の誤りは実行では確かめにくく、測定から除かれている。正しい説明でもテストが失敗する例がある |
| 生成した要求が実装されているかを、AI が示したコードの該当箇所を見て人が判定する（[要求生成の研究](https://arxiv.org/html/2606.25550v1)） | 実装済みとして生成した 114 件のうち、7 件（6.1%）は実装されていないと判定された | 該当箇所の検索が失敗すると判定を誤る。書き漏らした要求の割合は記載なし |
| 元の文書と生成した情報を双方向に比べ、根拠のない記述と失われた情報を分けて測る（[ReqGenX](https://arxiv.org/html/2607.16564v1)） | 根拠のない記述は多くの条件で 3% 未満、最大 9.2%。元の情報が残った割合は 35.6〜93.5% | 意味の近さによる近似であり、要求の正しさ全体は確かめられない |

- DocAgent の割合は論文の表から転記した。同じ表にある要素の件数から計算した値とは一致せず、割合の集計方法は確認できなかった。
- 文書検査の研究では、AI が書いた Java のメソッドの説明 540 件を人が確認した。最も良かった GPT-4 でも、約 5 分の 1 の説明に誤りがあった。文章の類似度や AI による整合性の判定など 9 種類の既存手法は、説明の正誤と統計的に有意な関係を示さなかった（[文書検査の研究](https://arxiv.org/html/2406.14836v1)）。2024 年の論文であり、使われたモデルも当時のものである。
- ReqGenX の 35.6〜93.5% は、要求仕様書を一文単位の情報に分解した段階の値である。中間文書まで進むと、GPT-4o を使った条件の一つで 23.5% まで下がった。著者は、重複や曖昧な記述を除いたことによる減少も含まれると説明している（[ReqGenX](https://arxiv.org/html/2607.16564v1)）。

**推測**: 根拠のない記述が少ないことと、必要な情報が残っていることは別に確認する必要がある。確認した資料には、生成した文書全体が元の情報の意味を保つことを保証する方法はなかった。

## 対象とするビューとの対応

次の表は確認した資料に基づく担当の分類であり、分類そのものは**推測**である。

| 対象とするビュー | 規則による近い出力 | AI による近い出力 | 確認できなかった部分 |
|---|---|---|---|
| 業務要件定義書 | Capella + M2Doc のシステム仕様書は任務・能力・関係者を含む。FRET は個々の要求を扱う | ReqGenX は既存のソフトウェア要求仕様書を分解し、同じ種類の文書の下書きを再構成する | 業務要件定義書としての生成例。人の作業を含む業務フローと業務上の決定理由をまとめた文書 |
| 詳細設計書 | Capella + M2Doc の論理仕様書、Spring Modulith の一覧表、Fern の API リファレンスが構造・インターフェース・データを部分的に扱う | CodeWiki はモジュールの説明と構成図、DocAgent は関数とクラスの説明をコードから書く | 処理順・条件分岐・データ更新・失敗時の処理をそろえた文書 |
| 学習資料 | 確認できなかった。Fern が掲載するチュートリアルは人が書く | LACY はコードを順に説明する資料と理解度の問題を作り、専門家が直す。Fern Clerk はガイドを書く | 規則だけで生成する例。役割ごとの理解要件に沿った構成 |
| AI 向けの開発コンテキスト | Fern の MCP サーバーと `llms.txt` は API や文書を利用する AI に情報を渡す。Structurizr の [MCP サーバー](https://docs.structurizr.com/ai/mcp)はモデルの検証と図の出力を提供する | Claude Code などの初期化コマンドは、コードを変更する AI 向けの指示ファイルをリポジトリから作る（[評価研究](https://arxiv.org/html/2602.11988v3)） | 要望・制約・委任範囲・再検証手順を一つの根拠から渡す例 |

指示ファイルの評価研究では、AI が作った指示ファイルの多くに構成の説明・使う道具・テスト方法が含まれていた。指示ファイルがない場合と比べ、課題の解決率に有意差はなく、推論費用は平均で 20% と 23% 増えた。二つの値は課題集ごとの結果である。人が書いた指示ファイルは AI が作ったものより解決率が有意に高かった。リポジトリからほかの文書を除くと、AI が作った指示ファイルで解決率が平均 2.7% 上がった（[評価研究](https://arxiv.org/html/2602.11988v3)）。

9 事例では、業務要件定義書と、変更判断に必要な情報をそろえた開発コンテキストの生成を確認できなかった。詳細設計書は一部の内容だけを扱う事例がある。学習資料は AI が下書きし、人が直す事例がある。

## 未決定の論点

- 対象とするビューのすべてを統一的に生成できるか。実現した事例は確認できていない。
- 生成したビューが内部表現の意味を保っていることをどう確認するか。

## この論点から得るもの

生成に必要な表現能力を明らかにし、共通内部表現の要件に使う。

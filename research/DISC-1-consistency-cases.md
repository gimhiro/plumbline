# DISC-1 整合性保証の事例調査

[全体](../README.md) ・ [DISC-1 整合性保証](../discussions/3-internal-representation/DISC-1-consistency.md) ・ [参考資料](references.md)

## 既存の事例

一次資料で確認した。どの事例も、実行による動作の確認はしていない。次の表は、確認日ごとの事例と版を示す。

| 確認日 | 事例と確認した版 |
|---|---|
| 2026-12-30 | ArchUnit 1.5.1、Spring Modulith 2.2.0、ShardStore の論文（SOSP 2021） |
| 2026-12-31 | Cedar の論文（FSE 2024）、Schemathesis 4.36.5 の文書と論文（2021）、Software Reflexion Models の論文（FSE 1995）、LLM による照合の論文 4 件（2025〜2026） |

論文で確認した事例の現状は確認していない。

資料とソースコードで確認した内容には出典を付ける。文末を「〜と考えられる」とした記述は調査担当の解釈であり、資料には記載がない。検証対象と保証の強さへの分類も、調査担当が DISC-1 整合性保証の[検証対象](../discussions/3-internal-representation/DISC-1-consistency.md#検証対象)と[保証の強さの区分](../discussions/3-internal-representation/DISC-1-consistency.md#保証の強さの区分)を当てはめたものである。

### 比較

次の表は、各事例の検証対象、保証の強さ、人が用意する主な入力を示す。

| 事例 | 検証対象 | 保証の強さ | 人が用意する主な入力 |
|---|---|---|---|
| ArchUnit | 構造。完全性と継続性は一部 | 全件の検査 | 規則または PlantUML のコンポーネント図 |
| Amazon S3 / ShardStore | 振る舞い、継続性 | 主に試した範囲での確認。小さなコードと一部の性質は証明 | 参照モデル、検査用のコード |
| Spring Modulith | 構造 | 全件の検査 | パッケージの配置、公開範囲と許可する依存の注釈 |
| Cedar | 振る舞い、継続性 | モデルの性質は証明。モデルと実装の一致は試した範囲での確認 | Lean のモデルと証明、入力の生成器 |
| Schemathesis | 振る舞い。完全性は一部 | 試した範囲での確認 | OpenAPI などの API 定義、独自の検査 |
| Software Reflexion Models | 構造、完全性 | 全件の検査 | 設計のモデル、コードとの対応表 |
| LLM による照合 | 意味、振る舞い。完全性は一部 | 方式により異なる。LLM の判定だけに頼る方式は保証の三区分のどれにも当たらない | 自然言語の要求、受け入れ条件、API の文書 |

業務要求と実装の対応を「意味」として直接確認する事例は LLM による照合だけである。ほかの六つの事例の資料には、上位の業務要求を満たすかの検証は記載がない。

### ArchUnit

Java のバイトコードを読み込み、パッケージやクラスの依存関係などを規則と照合するライブラリである（[User Guide §1](https://www.archunit.org/userguide/html/000_Index.html#_introduction)）。規則は Java で記述する。PlantUML のコンポーネント図から規則を生成する機能もある（[§8.5](https://www.archunit.org/userguide/html/000_Index.html#_plantuml_component_diagrams_as_rules)）。

#### 検証対象

ArchUnit の検証対象は以下である。

- 構造については、図を規則にした場合、読み込んだクラスの依存が図の矢印に従うかを検査する。図にない向きの依存は違反になる（[§8.5](https://www.archunit.org/userguide/html/000_Index.html#_plantuml_component_diagrams_as_rules)）。
- 完全性の一部については、どのコンポーネントにも属さないクラスを違反にする。ただし、依存がすべて無視の設定に当たるクラスは検査しない（[PlantUmlArchCondition](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L165)）。
- 継続性の一部については、既存の違反を記録し、以後は新しい違反だけを報告できる（[§8.6](https://www.archunit.org/userguide/html/000_Index.html#_freezing_arch_rules)）。

#### 保証の強さ

読み込んだクラスのうち規則の対象になるものをすべて照合する。保証の強さの区分は全件の検査に当たる。結果は読み込む範囲と設定に依存する。読み込んでいないクラスは、設定によって名前などの限られた情報だけで扱われる（[§6.1.1](https://www.archunit.org/userguide/html/000_Index.html#_dealing_with_missing_classes)）。

#### 入力と自動で得られる情報

ArchUnit の入力と自動で得られる情報は以下である。

- 人が用意して維持する入力は、規則または図、図の各コンポーネントに対応するパッケージの指定、読み込む範囲、無視する依存の設定である。
- 自動で得られる情報は、バイトコードから読み取ったクラス、メンバー、継承、呼び出しと依存の関係である（[§6.2](https://www.archunit.org/userguide/html/000_Index.html#_domain)）。

#### 検出できないもの

ArchUnit が検出できないものは以下である。

- 図にあるが実装にない依存は検出できない。検査は、クラスの実際の依存が許可された範囲に収まるかだけを確認する（[PlantUmlArchCondition](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L165)）。
- 図に書き忘れたコンポーネントへの依存は検出できない。この状態は、図に含まれる依存だけを確認する設定で起きる（[同ソースの説明](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L300)）。
- 無視の一覧に一致する違反は検出されない（[§7.8](https://www.archunit.org/userguide/html/000_Index.html#_ignoring_violations)）。
- 文字列で指定したクラスをリフレクションで呼ぶ依存や、コンパイル時に値へ置き換わる定数の参照は、バイトコードに型の参照が残らないため検出できないと考えられる。
- 依存が図に従っていても、処理の条件や結果が設計どおりかは分からないと考えられる。

### Amazon S3 / ShardStore

ShardStore は S3 のストレージノードで動くキーバリューストアである。4 万行を超える Rust の実装を、同じ Rust で記述した小さな参照モデルと比較する（[論文 §1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=1)、[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。論文は完全な形式検証を目標にしないと明記している。

#### 検証対象と保証の強さ

次の表は、確認する性質ごとの方法と保証の強さを示す。

| 確認する性質 | 方法 | 保証の強さ | 出典 |
|---|---|---|---|
| 逐次実行の結果 | ランダムな操作列を参照モデルと実装に与え、結果と状態を比較する | 試した範囲での確認 | [§4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=6) |
| クラッシュ後の整合性 | 操作列にクラッシュを加え、永続化済みと報告したデータを読めるかなどを確認する | 試した範囲での確認 | [§5](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=8) |
| 並行処理。小さく重要なコード | 手書きの検査コードの実行順を Loom ですべて検査する | 検査コードの範囲での証明 | [§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9) |
| 並行処理。全体を通した大きな検査 | 実行順を Shuttle でランダムに選ぶ | 試した範囲での確認 | [§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9) |
| 壊れたデータの読み込みで異常終了しないこと | Crux による記号実行。大きな入力はファジングで補う | 入力サイズの上限内での証明 | [§7](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=10) |

継続性と、報告された実績は以下である。

- 継続性については、参照モデルを単体テストのモックにも使用するため、機能の追加時にモデルを更新する必要がある（[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。コードカバレッジを用いて、検査の届かない箇所を特定する（[§4.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=7)）。AWS は 2021 年のブログで、デプロイのたびに検証すると述べている（[AWS Storage Blog](https://aws.amazon.com/blogs/storage/how-automated-reasoning-helps-us-innovate-at-s3-scale/)）。
- 本番に出る前に 16 件の問題を防いだと報告している（[§8.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。

#### 入力と自動で得られる情報

入力、自動で得られる情報、規模、開発の人員は以下である。

- 人が用意して維持する入力は、参照モデル、操作の種類の定義、比較する条件、引数の選び方の偏り、並行処理の検査コードである。
- 自動で得られる情報は、操作列と引数、失敗を再現する操作列とその縮小版、実行順、カバレッジである（[§4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=6)、[§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9)）。失敗の原因の診断は開発者が行う（[§8.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 規模は、実装 44,048 行に対し、参照モデルが 450 行、検査用のコードが 8,422 行である。合計は実装の約 20% に当たる（[図 6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=12)）。
- 初期の開発では形式手法の専門家 2 人が 9 か月専従し、3 人目が 3 か月加わった（[§8.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。

#### 検出できないもの

検出できないものは以下である。

- 試していない操作列や状態にある不具合は検出できない。検査の成功はコードの正しさを意味しないと論文に記載されている。キャッシュの設定が大きすぎて検査が届かず、人のコードレビューで発見された例がある（[§8.3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 並行処理中のクラッシュに関する性質は検出できない（[§3.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。可用性と性能も対象外である（[§3.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=4)）。
- ディスク容量などの資源の枯渇は検出できない（[§4.4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=8)）。
- 通信プロトコルの解析、リクエストの振り分け、業務ロジックの多くは検出できない。論文の時点では検証に取り組んでいる途中である（[§8.3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 参照モデル自体が意図と違い、実装も同じように違う場合は、比較しても差が出ないと考えられる。論文にはモデルの性質を別に証明する試みが記載されているが、初期の経験にとどまる（[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。
- 参照モデルを小さく記述できたのは、キーと値の対応という単純な仕様で表せたためであると考えられる。業務規則の多いアプリケーションで同じ比率になるとは限らないと考えられる。

### Spring Modulith

Spring Boot アプリケーションのコードからモジュールのモデルを生成し、制約の検証と設計資料の生成の両方に使用する（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.application-modules)、[Documentation](https://docs.spring.io/spring-modulith/reference/documentation.html)）。コードの読み込みには ArchUnit を使用する（[ApplicationModules](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModules.java)）。

#### 検証対象

検証対象は以下である。

- 構造については、次の三つを検証する（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
  - モジュール間に循環がない。
  - 他モジュールの内部パッケージを参照しない。`OPEN` と宣言したモジュールへの参照は許可する。
  - 許可する依存を宣言した場合は、それ以外のモジュールに依存しない。宣言は任意である。
- jMolecules の ArchUnit 連携がクラスパスにあると、ドメイン駆動設計などの規則も検証する（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
- モジュール単位の結合テストを実行する機能がある。テストの内容は人が記述する（[Testing](https://docs.spring.io/spring-modulith/reference/testing.html)）。

#### 保証の強さ

対象パッケージのクラスの依存をすべて照合する。保証の強さの区分は全件の検査に当たる。標準ではテストのクラスと生成されたクラスを除く（[ApplicationModules](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModules.java)）。

#### 入力と自動で得られる情報

入力と自動で得られる情報は以下である。

- 人が用意して維持する入力は、モジュールに対応するパッケージの配置である。必要に応じて、許可する依存を `@ApplicationModule` で、公開範囲を `@NamedInterface` で記載する（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.explicit-dependencies)）。
- 自動で得られる情報は、モジュールの一覧、含まれる Spring Bean、モジュール間の依存である（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.application-modules)）。生成できる資料は [DISC-2 ビューの自動生成の事例調査](DISC-2-view-generation-cases.md#spring-modulith)で扱う。

#### 検出できないもの

検出できないものは以下である。

- 宣言したが使われていない依存は検出できない。検証は実際の依存を一つずつ確認し、宣言に対応する依存の有無は確認しない（[ApplicationModule](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModule.java#L415)）。
- 許可する依存を宣言していないモジュールで増えた、公開 API への依存は、循環しない限り違反にならない（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
- モデルはコードから生成されるため、コードと注釈が一緒に誤って変わると違反にならないと考えられる。独立した設計書との一致を確認するには、別の入力との比較が必要であると考えられる。
- ArchUnit と同じく、リフレクションによる依存と、処理の条件や結果の誤りは検出できないと考えられる。

### Cedar

Cedar はアプリケーションの認可の規則を記述する言語である。仕様に当たる実行可能なモデルを Lean で記述し、本番の実装を Rust で記述する。同じ入力を両方に与えて結果を比較する（[論文 §1](https://arxiv.org/pdf/2407.01688#page=1)、[§4](https://arxiv.org/pdf/2407.01688#page=4)）。

#### 検証対象と保証の強さ

次の表は、確認する性質ごとの方法と保証の強さを示す。

| 確認する性質 | 方法 | 保証の強さ | 出典 |
|---|---|---|---|
| モデルが設計上の性質を満たすこと。禁止の規則が許可より優先される、許可の規則がなければ拒否するなど | Lean による証明 | モデルの範囲での証明 | [§3.2](https://arxiv.org/pdf/2407.01688#page=3) |
| 認可の判定と規則の検査で、モデルと実装の結果が一致すること | ランダムな入力による差分テスト | 試した範囲での確認 | [§4](https://arxiv.org/pdf/2407.01688#page=4) |
| モデルのない部分の性質。構文解析と整形の往復など | 性質に基づくテスト | 試した範囲での確認 | [§4.2](https://arxiv.org/pdf/2407.01688#page=5) |

継続性と、報告された実績は以下である。

- 継続性については、サポート中の版を対象に毎日、検査の対象ごとに 6 時間実行する（[§4.3](https://arxiv.org/pdf/2407.01688#page=5)）。
- 証明の過程で 4 件、差分テストと性質に基づくテストで 21 件の不具合を発見して修正した（[§1](https://arxiv.org/pdf/2407.01688#page=2)）。差分テストで発見された不具合には、モデル側の誤りも含まれる（[表 3](https://arxiv.org/pdf/2407.01688#page=8)）。

#### 入力と自動で得られる情報

入力、自動で得られる情報、規模は以下である。

- 人が用意して維持する入力は、モデル、証明、検査する性質、入力の生成器である。
- 自動で得られる情報は、生成した入力、モデルと実装の結果の差、カバレッジである（[§4](https://arxiv.org/pdf/2407.01688#page=4)）。
- 規模は、Rust の本番コード 15,693 行に対し、モデルが 1,673 行、証明が 5,714 行である。本番コードは、モデルのない構文解析器 4,114 行を含む（[表 1](https://arxiv.org/pdf/2407.01688#page=3)）。

#### 検出できないもの

検出できないものは以下である。

- 生成器が生成しない入力で起きる不具合は検出できない。構文の誤った規則や、テストの対象にしなかった API で見逃しがあった（[§4.3](https://arxiv.org/pdf/2407.01688#page=5)、[表 4](https://arxiv.org/pdf/2407.01688#page=8)）。
- 利用者が記述した認可の規則が、意図した権限の設計と合っているかは判定できない。規則を正しく記述する責任は利用者にある（[Security](https://docs.cedarpolicy.com/other/security.html)）。
- 業務アプリケーションに同じ方法を使用する場合は、業務規則ごとにモデルを記述する必要があると考えられる。モデルが業務要求と違っていれば、実装と一致しても誤りは残ると考えられる。

### Schemathesis

OpenAPI や GraphQL などの API 定義からテストの入力を作成し、動いている API の応答を定義と照合するツールである（[論文 §1](https://arxiv.org/pdf/2112.10328#page=1)、[Checks](https://schemathesis.readthedocs.io/en/stable/reference/checks/)）。

#### 検証対象

検証対象は以下である。

- 振る舞いについては、応答の状態コード、ヘッダー、本文の形式が定義に合うかを検査する。定義に反する入力を拒否し、定義に合う入力を受け付けるかも検査する（[Checks](https://schemathesis.readthedocs.io/en/stable/reference/checks/#core-response-validation)）。
- 複数の操作にまたがる振る舞いについては、削除した資源が残っていないか、作成した資源を取得できるかを検査する。操作の間のつながりが分かる場合に限る（[Stateful behavior](https://schemathesis.readthedocs.io/en/stable/reference/checks/#stateful-behavior)）。
- 完全性の一部については、双方向で次の違いを検出する。

| 方向 | 検出するもの | 出典 |
|---|---|---|
| 実装にあって定義にない | 定義にない状態コード | [status_code_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#status_code_conformance) |
| 実装にあって定義にない | 定義にあるパスで受け付ける、定義にない HTTP メソッド | [unsupported_method](https://schemathesis.readthedocs.io/en/stable/reference/checks/#unsupported_method) |
| 定義にあって実装にない | 応答に欠けている必須の項目 | [response_schema_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#response_schema_conformance) |
| 定義にあって実装にない | `Allow` ヘッダーに含まれない HTTP メソッド。応答にこのヘッダーがある場合に限る | [allow_header_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#allow_header_conformance) |

#### 保証の強さ

定義の制約から作成した境界値と、ランダムな入力を使用する（[Data generation](https://schemathesis.readthedocs.io/en/stable/explanations/data-generation/#testing-phases)）。保証の強さの区分は試した範囲での確認に当たる。

#### 入力と自動で得られる情報

入力と自動で得られる情報は以下である。

- 人が用意して維持する入力は、API 定義、認証情報、テスト用のデータである。API に固有の規則を確認するには、独自の検査を Python で記述する（[Extending](https://schemathesis.readthedocs.io/en/stable/guides/extending/#custom-validation-checks)）。
- 自動で得られる情報は、入力、定義との違い、失敗を再現する縮小した入力である（[Data generation](https://schemathesis.readthedocs.io/en/stable/explanations/data-generation/#shrinking-and-failure-handling)）。

#### 検出できないもの

検出できないものは以下である。

- 定義に記述できない制約への違反は検出できない。論文はデータベースの制約、時刻の順序、エンドポイント間の関係を例に挙げ、人の判断と手書きのテストが引き続き必要だとしている（[論文 §1](https://arxiv.org/pdf/2112.10328#page=1)）。
- 定義に記載されていないパスは検出できないと考えられる。入力は定義から作成するため、そのパスにはリクエストを送らないと考えられる。
- 定義にあって実装にないパスは、確実には検出できないと考えられる。404 は標準の設定で許容される応答に含まれ（[positive_data_acceptance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#positive_data_acceptance)）、応答の 1 割以上が 404 の場合はテスト用データの不足として警告される（[missing_test_data](https://schemathesis.readthedocs.io/en/stable/reference/warnings/#missing_test_data)）。定義に 404 がなければ、定義にない状態コードとして違反と判定されると考えられる。
- [返金の例](../examples/refund.md)で残額と同額の申請が拒否される不具合は、残額との関係が定義にないため標準の検査では業務規則の違反と判定できないと考えられる。BIZREQ-2 部分返金の許可を独自の検査として記述する必要があると考えられる。

### Software Reflexion Models

人が記述した設計のモデルと、コードから抽出した呼び出しなどの関係を、対応表を使用して比較する手法である（[論文 §1](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=1)）。1995 年の論文であり、設計にあって実装にないものと、実装にあって設計にないものの両方を示す。

#### 検証対象

検証対象は以下である。

- 構造と完全性については、比較の結果を次の表のとおり三つに分ける（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=3)）。

| 結果 | 意味 |
|---|---|
| convergence | 設計と実装の両方にある関係 |
| divergence | 実装にあって設計にない関係 |
| absence | 設計にあって実装にない関係 |

- この手法は、25 万行の NetBSD と 100 万行を超える Excel の構造の把握に使用された。6,000 行の C++ の実装を事前の設計書と比較し、すべて一致した例もある（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=2)、[§4](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=7)）。

#### 保証の強さ

抽出した関係のうち対応表に当たるものをすべて比較する。保証の強さの区分は全件の検査に当たる。

#### 入力と自動で得られる情報

入力と自動で得られる情報は以下である。

- 人が用意して維持する入力は、設計のモデルと対応表である。対応表は正規表現でまとめて記述できる（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=3)）。Excel の例では対応表が約 1,000 項目に達した（[§4](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=7)）。
- 自動で得られる情報は、別のツールでコードから抽出した関係、三つに分けた結果、各結果の元になったコードの箇所である。

#### 検出できないもの

検出できないものは以下である。

- 対応表に含めていないコードの関係は検出できない。対応表から漏れた要素を確認する問い合わせはある（[§6](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=9)）。
- absence の原因は区別できない。実装がない場合と対応表が不完全な場合があり、人が確認する（[§6](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=9)）。
- 比較するのは要素の間の関係であるため、処理の条件や結果の違いと、業務規則の実装漏れは分からないと考えられる。

### LLM による要求や文書とコードの照合

自然言語の要求や文書とコードの不一致を LLM で検出する方法である。実務の報告 2 件、テストを組み合わせる研究 1 件、LLM の判定の誤りを測定した研究 1 件を確認した。次の表は、各資料が照合する対象と方法を示す。

| 資料 | 照合するもの | 方法 |
|---|---|---|
| [ARC-V](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf)（JPMorganChase、2026） | チケットの要求・受け入れ条件と、変更したコード | 受け入れ条件ごとに LLM が充足を判定し、不一致と漏れを指摘する（[§3.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=4)） |
| [NIO の事例](https://arxiv.org/pdf/2605.17926)（2026） | 車載 WiFi のセキュリティ要求とコード | LLM が要求から検証できる規則を抽出し、別の段階でコードと照合する。曖昧な要求と矛盾する要求は規則にせず、問題として記録する（[§II](https://arxiv.org/pdf/2605.17926#page=2)） |
| [CASCADE](https://arxiv.org/pdf/2604.19400)（2026） | メソッドの文書とコード | LLM が文書からテストとコードを別々に生成する。既存のコードが失敗し、生成したコードが成功するテストがある場合などに限って報告する（[§1](https://arxiv.org/pdf/2604.19400#page=4)） |
| [Jin と Chen の研究](https://arxiv.org/pdf/2508.12358)（2025） | 小さなプログラムの課題文と正しいコード | 正しいコードを LLM が要求どおりと判定する割合を測定する（[§2.2](https://arxiv.org/pdf/2508.12358#page=2)） |

#### 検証対象と保証の強さ

検証対象と保証の強さは以下である。

- ARC-V と NIO の事例は意味と振る舞いを対象とする。ARC-V は要求にあって実装にないものも指摘する（[§3.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=4)）。結果は LLM の判定であり、三つの保証の強さのどれにも当たらない。ARC-V では指摘の採否を開発者が決め、その後に 2 人以上でコードをレビューする（[§3](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=3)）。
- CASCADE は振る舞いを対象とする。テストを実行するため試した範囲での確認に近いが、期待する結果を LLM が生成するため、テスト自体が誤る場合がある。

#### 誤検出と見逃しの測定結果

次の表は、資料ごとの誤検出と見逃しの測定結果を示す。

| 資料 | 誤検出 | 見逃し |
|---|---|---|
| ARC-V | 誤検出の割合として示した値はない | 79% という値があるが、説明が一致しない。概要は本番環境で発生した不具合のうち事前に検出した割合とし、評価の節は不具合を予測したチケットのうち実際に不具合があった割合とする（[概要](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=1)、[§4.2.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=9)） |
| NIO の事例 | 指摘 8 件のうち、人が確認した範囲で 0 件。確認した件数は記載がない（[§III](https://arxiv.org/pdf/2605.17926#page=3)） | 測定していない（[§III](https://arxiv.org/pdf/2605.17926#page=3)） |
| CASCADE。不一致と一致が半数ずつのデータ | 適合率 0.88（[表 3](https://arxiv.org/pdf/2604.19400#page=16)） | 再現率 0.21。不一致の約 8 割を見逃す（[表 3](https://arxiv.org/pdf/2604.19400#page=16)） |
| CASCADE。実際のリポジトリ | 9 件のリポジトリの合計で誤検出 44 件、正しい検出 30 件。合計は表の値から計算した（[表 4](https://arxiv.org/pdf/2604.19400#page=18)） | 記載がない |
| Jin と Chen の研究 | 判定だけを求めると正しいコードの 20.0〜47.6%、説明と修正案も求めると 25.0〜89.0% を要求に合わないと判定した。値は表の正答率から計算した（[表 1](https://arxiv.org/pdf/2508.12358#page=3)） | 正しいコードだけを使うため測定していない |

- ARC-V の評価には、別の LLM による自動の判定を使用する。その説明を人が確認したところ、抽出したチケットの 80% で正しかった（[§4.1](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=8)）。
- Jin と Chen の研究のモデルは GPT-4o、Claude 3.5 Sonnet、Gemini 2.0 Flash である。要求から義務を抽出してから照合する指示などでは、多くの条件で正答率が上がった（[表 2](https://arxiv.org/pdf/2508.12358#page=4)）。
- 資料ごとに対象と指標が異なるため、数値は相互に比較できない。

#### 入力と自動で得られる情報

入力と自動で得られる情報は以下である。

- 人が用意して維持する入力は、要求、受け入れ条件、API の文書、要求とコードの変更の対応である。ARC-V はチケットに結び付いた commit を使用する。
- 自動で得られる情報は、不一致の候補とその説明である。NIO の事例では要求自体の問題も得られ、222 項目から 75 件の問題を報告した（[§III](https://arxiv.org/pdf/2605.17926#page=3)）。

#### 検出の限界と未確認の範囲

検出の限界と未確認の範囲は以下である。

- 要求とコードの対応が分からない部分は、検出の限界に当たる。NIO の事例では、対応の情報が欠けていたため判断が分かれた指摘があった（[§III](https://arxiv.org/pdf/2605.17926#page=3)）。
- 文書の記述が足りない部分の正誤も、検出の限界に当たる。CASCADE では、生成したテストとコードが同じ誤った仮定を立てた例がある（[§6.2](https://arxiv.org/pdf/2604.19400#page=17)）。
- 実装にあって要求にないものの検出は、確認できていない。4 件の資料には、これを網羅して検出したという記載がない。
- 指摘がないことは、要求を満たすことの根拠にならないと考えられる。見逃しの割合が高いか、測定されていないためであると考えられる。

### 確認できなかったこと

2026-12-31 の検索は英語の 3 件で、要求や設計書とコードの不一致の検出、LLM による要求の充足の判定、業務規則とコードの双方向の対応を対象とした。この検索の結果は以下である。

- 業務規則の実装について、設計にあって実装にないものと、実装にあって設計にないものの両方を網羅して検出した事例は見つからなかった。双方向の検出を確認できたのは、構造の関係と API 定義の一部である。
- 業務要求とコードの照合で、誤検出と見逃しの両方を測定した実務の事例は見つからなかった。

DMN の決定表と実装を照合する方法は調査していない。

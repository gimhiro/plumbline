# DISC-1 整合性保証

[議論の現状](../REVIEW.md) ・ [概念モデルと用語](../concept/model.md) ・ [DISC-2 ビューの自動生成](DISC-2-view-generation.md)

大課題「③ 共通内部表現の構築」に属する論点である。

## 問い

**ソースコードと設計書が整合していることを、どのように機械的に保証できるか。**

[実現性の見込みと根拠](#実現性の見込みと根拠) ・ [返金の例での判定](#返金の例での判定) ・ [共通内部表現の要件候補](#共通内部表現の要件候補) ・ [試作で確かめること](#試作で確かめること) ・ [未決定の論点](#未決定の論点)

## 検証対象

保証する内容が異なる五つの問題を区別する。

| 検証対象 | 確認すること |
|---|---|
| 構造 | 設計上の構造・依存関係と実装が一致するか |
| 振る舞い | 設計上の条件・状態遷移・処理結果と実装が一致するか |
| 完全性 | 設計書に存在しない実装や、実装されていない設計を検出できるか |
| 意味 | 実装が上位の業務要求を満たしているか |
| 継続性 | 変更を繰り返しても整合性を維持できるか |

## 既存の事例

一次資料で確認した。どの事例も動かして試してはいない。

| 確認日 | 事例と確認した版 |
|---|---|
| 2026-12-30 | ArchUnit 1.5.1、Spring Modulith 2.2.0、ShardStore の論文（SOSP 2021） |
| 2026-12-31 | Cedar の論文（FSE 2024）、Schemathesis 4.36.5 の文書と論文（2021）、Software Reflexion Models の論文（FSE 1995）、LLM による照合の論文 4 件（2025〜2026） |

論文で確認した事例の現状は確認していない。

資料とソースコードで確認した内容には出典を付ける。「推測」と書いた項目は調査担当の解釈であり、資料には記載がない。検証対象と保証の強さへの分類も、調査担当がこの文書の区分を当てはめたものである。

### 保証の強さの区分

| 区分 | 意味 |
|---|---|
| 証明 | 定めた範囲のすべての入力や実行順で性質が成り立つことを示す |
| 全件の検査 | 対象に含めたコードの要素をすべて規則と照合する。実行時の動作は対象に含まない |
| 試した範囲での確認 | 生成した入力や実行順で違反がないことを確認する。試していない場合の違反は残りうる |

### 比較

| 事例 | 検証対象 | 保証の強さ | 人が用意する主な入力 |
|---|---|---|---|
| ArchUnit | 構造。完全性と継続性は一部 | 全件の検査 | 規則または PlantUML のコンポーネント図 |
| Amazon S3 / ShardStore | 振る舞い、継続性 | 主に試した範囲での確認。小さなコードと一部の性質は証明 | 参照モデル、検査用のコード |
| Spring Modulith | 構造 | 全件の検査 | パッケージの配置、公開範囲と許可する依存の注釈 |
| Cedar | 振る舞い、継続性 | モデルの性質は証明。モデルと実装の一致は試した範囲での確認 | Lean のモデルと証明、入力の生成器 |
| Schemathesis | 振る舞い。完全性は一部 | 試した範囲での確認 | OpenAPI などの API 定義、独自の検査 |
| Software Reflexion Models | 構造、完全性 | 全件の検査 | 設計のモデル、コードとの対応表 |
| LLM による照合 | 意味、振る舞い。完全性は一部 | 方式により異なる。LLM の判定だけに頼る方式は上の三区分のどれにも当たらない | 自然言語の要求、受け入れ条件、API の文書 |

業務要求と実装の対応を「意味」として直接調べる事例は LLM による照合だけである。ほかの六つの事例の資料には、上位の業務要求を満たすかの検証は記載がない。

### ArchUnit

Java のバイトコードを読み込み、パッケージやクラスの依存関係などを規則と照合するライブラリである（[User Guide §1](https://www.archunit.org/userguide/html/000_Index.html#_introduction)）。規則は Java で書く。PlantUML のコンポーネント図から規則を作る機能もある（[§8.5](https://www.archunit.org/userguide/html/000_Index.html#_plantuml_component_diagrams_as_rules)）。

**検証対象**

- 構造: 図を規則にすると、読み込んだクラスの依存が図の矢印に従うかを検査する。図にない向きの依存は違反になる（[§8.5](https://www.archunit.org/userguide/html/000_Index.html#_plantuml_component_diagrams_as_rules)）。
- 完全性の一部: どのコンポーネントにも属さないクラスを違反にする。ただし、依存がすべて無視の設定に当たるクラスは検査しない（[PlantUmlArchCondition](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L165)）。
- 継続性の一部: 既存の違反を記録し、以後は新しい違反だけを報告できる（[§8.6](https://www.archunit.org/userguide/html/000_Index.html#_freezing_arch_rules)）。

**保証の強さ**

- 読み込んだクラスのうち規則の対象になるものをすべて照合する。区分は全件の検査に当たる。
- 結果は読み込む範囲と設定に依存する。読み込んでいないクラスは、設定によって名前などの限られた情報だけで扱われる（[§6.1.1](https://www.archunit.org/userguide/html/000_Index.html#_dealing_with_missing_classes)）。

**入力と自動で得られる情報**

- 人が用意して維持する入力: 規則または図、図の各コンポーネントに対応するパッケージの指定、読み込む範囲、無視する依存の設定。
- 自動で得られる情報: バイトコードから読み取ったクラス、メンバー、継承、呼び出しと依存の関係（[§6.2](https://www.archunit.org/userguide/html/000_Index.html#_domain)）。

**検出できないもの**

- 図にあるが実装にない依存。検査はクラスの実際の依存が許可された範囲に収まるかだけを調べる（[PlantUmlArchCondition](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L165)）。
- 図に書き忘れたコンポーネントへの依存。図に含まれる依存だけを調べる設定で起きる（[同ソースの説明](https://github.com/TNG/ArchUnit/blob/v1.5.1/archunit/src/main/java/com/tngtech/archunit/library/plantuml/rules/PlantUmlArchCondition.java#L300)）。
- 無視の一覧に一致する違反（[§7.8](https://www.archunit.org/userguide/html/000_Index.html#_ignoring_violations)）。
- 推測: 文字列で指定したクラスをリフレクションで呼ぶ依存や、コンパイル時に値へ置き換わる定数の参照は、バイトコードに型の参照が残らないため検出できない。
- 推測: 依存が図に従っていても、処理の条件や結果が設計どおりかは分からない。

### Amazon S3 / ShardStore

ShardStore は S3 のストレージノードで動くキーバリューストアである。4 万行を超える Rust の実装を、同じ Rust で書いた小さな参照モデルと比較する（[論文 §1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=1)、[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。論文は完全な形式検証を目標にしないと明記している。

**検証対象と保証の強さ**

| 確認する性質 | 方法 | 保証の強さ | 出典 |
|---|---|---|---|
| 逐次実行の結果 | ランダムな操作列を参照モデルと実装に与え、結果と状態を比較する | 試した範囲での確認 | [§4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=6) |
| クラッシュ後の整合性 | 操作列にクラッシュを加え、永続化済みと報告したデータを読めるかなどを調べる | 試した範囲での確認 | [§5](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=8) |
| 並行処理。小さく重要なコード | 手書きの検査コードの実行順を Loom ですべて調べる | 検査コードの範囲での証明 | [§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9) |
| 並行処理。全体を通した大きな検査 | 実行順を Shuttle でランダムに選ぶ | 試した範囲での確認 | [§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9) |
| 壊れたデータの読み込みで異常終了しないこと | Crux による記号実行。大きな入力はファジングで補う | 入力サイズの上限内での証明 | [§7](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=10) |

- 継続性: 参照モデルを単体テストのモックにも使うため、機能の追加時にモデルの更新が必要になる（[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。コードカバレッジで検査の届かない箇所を探す（[§4.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=7)）。AWS は 2021 年のブログで、デプロイのたびに検証すると述べている（[AWS Storage Blog](https://aws.amazon.com/blogs/storage/how-automated-reasoning-helps-us-innovate-at-s3-scale/)）。
- 本番に出る前に 16 件の問題を防いだと報告している（[§8.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。

**入力と自動で得られる情報**

- 人が用意して維持する入力: 参照モデル、操作の種類の定義、比較する条件、引数の選び方の偏り、並行処理の検査コード。
- 自動で得られる情報: 操作列と引数、失敗を再現する操作列とその縮小版、実行順、カバレッジ（[§4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=6)、[§6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=9)）。失敗の原因の診断は開発者が行う（[§8.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 規模: 実装 44,048 行に対し、参照モデルは 450 行、検査用のコードは 8,422 行である。合計は実装の約 20% に当たる（[図 6](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=12)）。
- 初期の開発では形式手法の専門家 2 人が 9 か月専従し、3 人目が 3 か月加わった（[§8.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。

**検出できないもの**

- 試していない操作列や状態にある不具合。検査の成功はコードの正しさを意味しないと論文に書かれている。キャッシュの設定が大きすぎて検査が届かず、人のコードレビューで見つかった例がある（[§8.3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 並行処理中のクラッシュに関する性質（[§3.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。可用性と性能も対象外である（[§3.1](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=4)）。
- ディスク容量などの資源の枯渇（[§4.4](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=8)）。
- 通信プロトコルの解析、リクエストの振り分け、業務ロジックの多く。論文の時点では検証に取り組んでいる途中である（[§8.3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=11)）。
- 推測: 参照モデル自体が意図と違い、実装も同じように違う場合は、比較しても差が出ない。論文にはモデルの性質を別に証明する試みが書かれているが、初期の経験にとどまる（[§3.2](https://jamesbornholt.com/papers/shardstore-sosp21.pdf#page=5)）。
- 推測: 参照モデルを小さく書けたのは、キーと値の対応という単純な仕様で表せたためである。業務規則の多いアプリケーションで同じ比率になるとは限らない。

### Spring Modulith

Spring Boot アプリケーションのコードからモジュールのモデルを作り、制約の検証と設計資料の生成の両方に使う（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.application-modules)、[Documentation](https://docs.spring.io/spring-modulith/reference/documentation.html)）。コードの読み込みには ArchUnit を使う（[ApplicationModules](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModules.java)）。

**検証対象**

- 構造: 次の三つを検証する（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
  - モジュール間に循環がない。
  - 他モジュールの内部パッケージを参照しない。`OPEN` と宣言したモジュールへの参照は許可する。
  - 許可する依存を宣言した場合は、それ以外のモジュールに依存しない。宣言は任意である。
- jMolecules の ArchUnit 連携がクラスパスにあると、ドメイン駆動設計などの規則も検証する（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
- モジュール単位の結合テストを実行する機能がある。テストの内容は人が書く（[Testing](https://docs.spring.io/spring-modulith/reference/testing.html)）。

**保証の強さ**

- 対象パッケージのクラスの依存をすべて照合する。区分は全件の検査に当たる。標準ではテストのクラスと生成されたクラスを除く（[ApplicationModules](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModules.java)）。

**入力と自動で得られる情報**

- 人が用意して維持する入力: モジュールに対応するパッケージの配置。必要に応じて `@ApplicationModule` による許可する依存、`@NamedInterface` による公開範囲を書く（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.explicit-dependencies)）。
- 自動で得られる情報: モジュールの一覧、含まれる Spring Bean、モジュール間の依存（[Fundamentals](https://docs.spring.io/spring-modulith/reference/fundamentals.html#modules.application-modules)）。生成できる資料は [DISC-2 ビューの自動生成](DISC-2-view-generation.md)で扱う。

**検出できないもの**

- 宣言したが使われていない依存。検証は実際の依存を一つずつ調べ、宣言に対応する依存の有無を調べない（[ApplicationModule](https://github.com/spring-projects/spring-modulith/blob/2.2.0/spring-modulith-core/src/main/java/org/springframework/modulith/core/ApplicationModule.java#L415)）。
- 許可する依存を宣言していないモジュールで増えた、公開 API への依存。循環しない限り違反にならない（[Verification](https://docs.spring.io/spring-modulith/reference/verification.html)）。
- 推測: モデルはコードから作られるため、コードと注釈が一緒に誤って変わると違反にならない。独立した設計書との一致を調べるには、別の入力との比較が必要になる。
- 推測: ArchUnit と同じく、リフレクションによる依存と、処理の条件や結果の誤りは検出できない。

### Cedar

Cedar はアプリケーションの認可の規則を書く言語である。仕様に当たる実行可能なモデルを Lean で書き、本番の実装を Rust で書く。同じ入力を両方に与えて結果を比較する（[論文 §1](https://arxiv.org/pdf/2407.01688#page=1)、[§4](https://arxiv.org/pdf/2407.01688#page=4)）。

**検証対象と保証の強さ**

| 確認する性質 | 方法 | 保証の強さ | 出典 |
|---|---|---|---|
| モデルが設計上の性質を満たすこと。禁止の規則が許可より優先される、許可の規則がなければ拒否するなど | Lean による証明 | モデルの範囲での証明 | [§3.2](https://arxiv.org/pdf/2407.01688#page=3) |
| 認可の判定と規則の検査で、モデルと実装の結果が一致すること | ランダムな入力による差分テスト | 試した範囲での確認 | [§4](https://arxiv.org/pdf/2407.01688#page=4) |
| モデルのない部分の性質。構文解析と整形の往復など | 性質に基づくテスト | 試した範囲での確認 | [§4.2](https://arxiv.org/pdf/2407.01688#page=5) |

- 継続性: サポート中の版を対象に毎日、検査の対象ごとに 6 時間実行する（[§4.3](https://arxiv.org/pdf/2407.01688#page=5)）。
- 証明の過程で 4 件、差分テストと性質に基づくテストで 21 件の不具合を見つけて直した（[§1](https://arxiv.org/pdf/2407.01688#page=2)）。差分テストで見つかった不具合には、モデル側の誤りも含まれる（[表 3](https://arxiv.org/pdf/2407.01688#page=8)）。

**入力と自動で得られる情報**

- 人が用意して維持する入力: モデル、証明、検査する性質、入力の生成器。
- 自動で得られる情報: 生成した入力、モデルと実装の結果の差、カバレッジ（[§4](https://arxiv.org/pdf/2407.01688#page=4)）。
- 規模: Rust の本番コード 15,693 行に対し、モデルは 1,673 行、証明は 5,714 行である。本番コードにはモデルのない構文解析器 4,114 行を含む（[表 1](https://arxiv.org/pdf/2407.01688#page=3)）。

**検出できないもの**

- 生成器が作らない入力で起きる不具合。構文の誤った規則や、テストの対象にしなかった API で見逃しがあった（[§4.3](https://arxiv.org/pdf/2407.01688#page=5)、[表 4](https://arxiv.org/pdf/2407.01688#page=8)）。
- 利用者が書いた認可の規則が、意図した権限の設計と合っているか。規則を正しく書く責任は利用者にある（[Security](https://docs.cedarpolicy.com/other/security.html)）。
- 推測: 業務アプリケーションに同じ方法を使う場合は、業務規則ごとにモデルを書く必要がある。モデルが業務要求と違っていれば、実装と一致しても誤りは残る。

### Schemathesis

OpenAPI や GraphQL などの API 定義からテストの入力を作り、動いている API の応答を定義と照合するツールである（[論文 §1](https://arxiv.org/pdf/2112.10328#page=1)、[Checks](https://schemathesis.readthedocs.io/en/stable/reference/checks/)）。

**検証対象**

- 振る舞い: 応答の状態コード、ヘッダー、本文の形式が定義に合うかを調べる。定義に反する入力を拒否し、定義に合う入力を受け付けるかも調べる（[Checks](https://schemathesis.readthedocs.io/en/stable/reference/checks/#core-response-validation)）。
- 複数の操作にまたがる振る舞い: 削除した資源が残っていないか、作成した資源を取得できるかを調べる。操作の間のつながりが分かる場合に限る（[Stateful behavior](https://schemathesis.readthedocs.io/en/stable/reference/checks/#stateful-behavior)）。
- 完全性の一部: 双方向で次の違いを検出する。

| 方向 | 検出するもの | 出典 |
|---|---|---|
| 実装にあって定義にない | 定義にない状態コード | [status_code_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#status_code_conformance) |
| 実装にあって定義にない | 定義にあるパスで受け付ける、定義にない HTTP メソッド | [unsupported_method](https://schemathesis.readthedocs.io/en/stable/reference/checks/#unsupported_method) |
| 定義にあって実装にない | 応答に欠けている必須の項目 | [response_schema_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#response_schema_conformance) |
| 定義にあって実装にない | `Allow` ヘッダーに含まれない HTTP メソッド。応答にこのヘッダーがある場合に限る | [allow_header_conformance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#allow_header_conformance) |

**保証の強さ**

- 定義の制約から作った境界値と、ランダムな入力を使う（[Data generation](https://schemathesis.readthedocs.io/en/stable/explanations/data-generation/#testing-phases)）。区分は試した範囲での確認に当たる。

**入力と自動で得られる情報**

- 人が用意して維持する入力: API 定義、認証情報、テスト用のデータ。API に固有の規則を調べるには、独自の検査を Python で書く（[Extending](https://schemathesis.readthedocs.io/en/stable/guides/extending/#custom-validation-checks)）。
- 自動で得られる情報: 入力、定義との違い、失敗を再現する縮小した入力（[Data generation](https://schemathesis.readthedocs.io/en/stable/explanations/data-generation/#shrinking-and-failure-handling)）。

**検出できないもの**

- 定義に書けない制約への違反。論文はデータベースの制約、時刻の順序、エンドポイント間の関係を例に挙げ、人の判断と手書きのテストが引き続き必要だとしている（[論文 §1](https://arxiv.org/pdf/2112.10328#page=1)）。
- 推測: 定義に書かれていないパス。入力を定義から作るため、そのパスにはリクエストを送らない。
- 推測: 定義にあって実装にないパスは、確実には検出できない。404 は標準の設定で許容される応答に含まれ（[positive_data_acceptance](https://schemathesis.readthedocs.io/en/stable/reference/checks/#positive_data_acceptance)）、応答の 1 割以上が 404 の場合はテスト用データの不足として警告される（[missing_test_data](https://schemathesis.readthedocs.io/en/stable/reference/warnings/#missing_test_data)）。定義に 404 がなければ、定義にない状態コードとして違反になる。
- 推測: [返金の例](../examples/refund.md)で残額と同額の申請が拒否される不具合は、残額との関係が定義にないため標準の検査では業務規則の違反と判定できない。BIZREQ-2 部分返金の許可を独自の検査として書く必要がある。

### Software Reflexion Models

人が書いた設計のモデルと、コードから抽出した呼び出しなどの関係を、対応表を使って比較する手法である（[論文 §1](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=1)）。1995 年の論文であり、設計にあって実装にないものと、実装にあって設計にないものの両方を示す。

**検証対象**

- 構造と完全性: 比較の結果を次の三つに分ける（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=3)）。

| 結果 | 意味 |
|---|---|
| convergence | 設計と実装の両方にある関係 |
| divergence | 実装にあって設計にない関係 |
| absence | 設計にあって実装にない関係 |

- 適用例: 25 万行の NetBSD と 100 万行を超える Excel の構造の把握に使われた。6,000 行の C++ の実装を事前の設計書と比較し、すべて一致した例もある（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=2)、[§4](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=7)）。

**保証の強さ**

- 抽出した関係のうち対応表に当たるものをすべて比較する。区分は全件の検査に当たる。

**入力と自動で得られる情報**

- 人が用意して維持する入力: 設計のモデルと対応表。対応表は正規表現でまとめて書ける（[§2](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=3)）。Excel の例では約 1,000 項目になった（[§4](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=7)）。
- 自動で得られる情報: 別のツールでコードから抽出した関係、三つに分けた結果、各結果の元になったコードの箇所。

**検出できないもの**

- 対応表に含めていないコードの関係。対応表から漏れた要素を調べる問い合わせはある（[§6](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=9)）。
- absence の原因の区別。実装がない場合と対応表が不完全な場合があり、人が調べる（[§6](https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf#page=9)）。
- 推測: 比較するのは要素の間の関係なので、処理の条件や結果の違いと、業務規則の実装漏れは分からない。

### LLM による要求や文書とコードの照合

自然言語の要求や文書とコードの不一致を LLM で見つける方法である。実務の報告 2 件、テストを組み合わせる研究 1 件、LLM の判定の誤りを測った研究 1 件を確認した。

| 資料 | 照合するもの | 方法 |
|---|---|---|
| [ARC-V](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf)（JPMorganChase、2026） | チケットの要求・受け入れ条件と、変更したコード | 受け入れ条件ごとに LLM が充足を判定し、不一致と漏れを指摘する（[§3.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=4)） |
| [NIO の事例](https://arxiv.org/pdf/2605.17926)（2026） | 車載 WiFi のセキュリティ要求とコード | LLM が要求から検証できる規則を抽出し、別の段階でコードと照合する。曖昧な要求と矛盾する要求は規則にせず、問題として記録する（[§II](https://arxiv.org/pdf/2605.17926#page=2)） |
| [CASCADE](https://arxiv.org/pdf/2604.19400)（2026） | メソッドの文書とコード | LLM が文書からテストとコードを別々に作る。既存のコードが失敗し、作ったコードが成功するテストがある場合などに限って報告する（[§1](https://arxiv.org/pdf/2604.19400#page=4)） |
| [Jin と Chen の研究](https://arxiv.org/pdf/2508.12358)（2025） | 小さなプログラムの課題文と正しいコード | 正しいコードを LLM が要求どおりと判定する割合を測る（[§2.2](https://arxiv.org/pdf/2508.12358#page=2)） |

**検証対象と保証の強さ**

- ARC-V と NIO の事例は意味と振る舞いを対象とする。ARC-V は要求にあって実装にないものも指摘する（[§3.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=4)）。結果は LLM の判定であり、三つの保証の強さのどれにも当たらない。ARC-V では指摘の採否を開発者が決め、その後に 2 人以上でコードをレビューする（[§3](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=3)）。
- CASCADE は振る舞いを対象とする。テストを実行するため試した範囲での確認に近いが、期待する結果を LLM が作るので、テスト自体が誤る場合がある。

**誤検出と見逃しの測定結果**

| 資料 | 誤検出 | 見逃し |
|---|---|---|
| ARC-V | 誤検出の割合として示した値はない | 79% という値があるが、説明が一致しない。概要は本番に出た不具合のうち事前に見つけた割合とし、評価の節は不具合を予測したチケットのうち実際に不具合があった割合とする（[概要](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=1)、[§4.2.2](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=9)） |
| NIO の事例 | 指摘 8 件のうち、人が確認した範囲で 0 件。確認した件数は記載がない（[§III](https://arxiv.org/pdf/2605.17926#page=3)） | 測定していない（[§III](https://arxiv.org/pdf/2605.17926#page=3)） |
| CASCADE。不一致と一致が半数ずつのデータ | 適合率 0.88（[表 3](https://arxiv.org/pdf/2604.19400#page=16)） | 再現率 0.21。不一致の約 8 割を見逃す（[表 3](https://arxiv.org/pdf/2604.19400#page=16)） |
| CASCADE。実際のリポジトリ | 9 件のリポジトリの合計で誤検出 44 件、正しい検出 30 件。合計は表の値から計算した（[表 4](https://arxiv.org/pdf/2604.19400#page=18)） | 記載がない |
| Jin と Chen の研究 | 判定だけを求めると正しいコードの 20.0〜47.6%、説明と修正案も求めると 25.0〜89.0% を要求に合わないと判定した。値は表の正答率から計算した（[表 1](https://arxiv.org/pdf/2508.12358#page=3)） | 正しいコードだけを使うため測定していない |

- ARC-V の評価には、別の LLM による自動の判定を使う。その説明を人が確認したところ、抽出したチケットの 80% で正しかった（[§4.1](https://solar.cs.ucl.ac.uk/pdf/baker2026fse.pdf#page=8)）。
- Jin と Chen の研究のモデルは GPT-4o、Claude 3.5 Sonnet、Gemini 2.0 Flash である。要求から義務を抽出してから照合する指示などでは、多くの条件で正答率が上がった（[表 2](https://arxiv.org/pdf/2508.12358#page=4)）。
- 資料ごとに対象と指標が異なるため、数値は相互に比較できない。

**入力と自動で得られる情報**

- 人が用意して維持する入力: 要求、受け入れ条件、API の文書、要求とコードの変更の対応。ARC-V はチケットに結び付いた commit を使う。
- 自動で得られる情報: 不一致の候補とその説明。NIO の事例では要求自体の問題も得られ、222 項目から 75 件の問題を報告した（[§III](https://arxiv.org/pdf/2605.17926#page=3)）。

**検出の限界と未確認の範囲**

- 要求とコードの対応が分からない部分。NIO の事例では、対応の情報が欠けていたため判断が分かれた指摘があった（[§III](https://arxiv.org/pdf/2605.17926#page=3)）。
- 文書の記述が足りない部分の正誤。CASCADE では、生成したテストとコードが同じ誤った仮定を置いた例がある（[§6.2](https://arxiv.org/pdf/2604.19400#page=17)）。
- 実装にあって要求にないもの。4 件の資料には、これを網羅して検出したという記載がない。
- 推測: 指摘がないことは、要求を満たすことの根拠にならない。見逃しの割合が高いか、測定されていないためである。

### 確認できなかったこと

2026-12-31 の検索は英語の 3 件で、要求や設計書とコードの不一致の検出、LLM による要求の充足の判定、業務規則とコードの双方向の対応を対象とした。次の内容は、確認した資料では見つからなかった。

- 業務規則の実装について、設計にあって実装にないものと、実装にあって設計にないものの両方を網羅して検出した事例。双方向の検出を確認できたのは、構造の関係と API 定義の一部である。
- 業務要求とコードの照合で、誤検出と見逃しの両方を測定した実務の事例。

DMN の決定表と実装を照合する方法は調べていない。

## 実現性の見込みと根拠

**結論案**　設計書の記述ごとに対象版の実装と照合した範囲と[保証の強さ](#保証の強さの区分)を示す。静的な依存は対象を列挙して全件を検査できる。業務規則は実装から独立に期待を定め、まず試した範囲での確認を目指す。適用条件を満たす反例が一件あれば規則への違反を示せる。

**検討の前提**　「意味」については決定者と適用条件を明記した業務要求が確定していると仮定する。結論は要求が正しく書かれている場合に限る。要求の特定は大課題①で扱う。

[概念モデル](../concept/model.md)に沿い、設計書の根拠となる期待と対象版のコード・設定を照合する。実装から抽出した事実をそのまま期待にすると、誤った実装からも一致する設計書を作れてしまう。照合結果が生成した文書に正しく伝わるかは [DISC-2 ビューの自動生成](DISC-2-view-generation.md) の問いである。

表の見込みは各事例から Plumbline に適用できる範囲を推測したものである。リンク先に事例で確認した事実を示す。

| 対象 | 見込みと保証の強さ | 根拠となる事例 | 前提と人が用意して維持する入力 |
|---|---|---|---|
| 構造 | **既存の技術でできる**。静的に抽出した依存は全件の検査 | [ArchUnit](#archunit) と [Spring Modulith](#spring-modulith) はクラスの依存を規則と照合する | 人が設計上の境界とコードの対応、許可・禁止する依存、読み込み範囲と除外条件を指定する |
| 振る舞い | **条件付きでできる**。入力・操作列ごとに試した範囲での確認。全入力や実行順を扱える小さな部分では証明も候補 | [ShardStore](#amazon-s3--shardstore) は参照モデルとの比較と一部の性質の証明を併用する | 状態と結果を観測できること。人が初期状態、操作、期待する遷移と結果、入力の選び方、証明する場合の範囲と性質を定める |
| 完全性 | **条件付きでできる**。列挙した構造上の関係は双方向に全件の検査。業務規則の過不足を網羅できるかは**分からない** | [Software Reflexion Models](#software-reflexion-models) は関係の差を両方向に示す。[Schemathesis](#schemathesis) の応答の検査は試した範囲に限る | 設計と実装の一覧を独立に得られること。人が比較単位と対応規則を定め、必須の関係と許可するだけの関係を分ける |
| 意味 | **条件付きでできる**。業務要求から導いた条件を実装が満たすかは試した範囲での確認 | [Cedar](#cedar) はモデルの性質を証明し、実装とは差分テストで照合する。業務要求への適用はこの二段階からの類推 | 業務上の結果を観測できること。人が要求を判定可能な条件に具体化し、要求との対応、例外、実装のどの値や事象を使うかを確認する |
| 継続性 | **条件付きでできる**。保証の強さは各版で再検証した方法に従う。テストを繰り返しても試した範囲での確認に限る | [ShardStore](#amazon-s3--shardstore) はデプロイごとに検証し、[Cedar](#cedar) は対象版ごとに毎日検査する | 検証に使った版と条件を特定できること。人が再検証の契機と対象を決め、要求・対応規則・検査の変更を管理する |

### 判定の限界

- **完全性**　実装から設計へは対応のない関係を探す。許可する関係を列挙し尽くした範囲なら、一覧にない関係を違反と判定できる。設計から実装へは必須の関係の欠落を探す。対応付けに漏れがあれば実装漏れとは断定できない。すべての呼び出しが対応しても、関数内に設計にない例外処理が紛れ込む余地がある。
- **意味**　要求を具体化した条件が正しいかと、実装がその条件に従うかを分ける。人が前者を確認し、機械が後者を検査する案である。モデルの性質を証明しても、実装との一致をテストしただけなら実装について言えるのは試した範囲までである。
- **継続性**　要求・実装・設定・対応規則・検査のいずれかが変わったら、影響を受ける判定は再検証まで未確認とする。影響を絞れなければ対象全体を再検証する。検査から外れた項目と既知の違反は、新しい違反がない場合も明示する。

### LLM の判定の扱い

[LLM による照合](#llm-による要求や文書とコードの照合)だけで得た指摘は人が調べる候補とし、保証の三区分には加えない案を推奨する。Jin と Chen の研究では正しいコードにも誤った指摘があり、ARC-V と NIO の事例からは指摘のない箇所にどれだけ違反が残るかを判断できない。LLM が作ったテストは人が要求に照らして期待値を確認し、実行した範囲だけを「試した範囲での確認」とする。

## 返金の例での判定

[返金の例](../examples/refund.md)を使った机上の検討である。対象は直列処理・一通貨・確定済み返金に限る。受領額 10,000 円から返金済みの 6,000 円を引くと残額は 4,000 円になる。表の実態は例のコードからの予測か、検出を試すために仮定した変更である。

| 対象 | 検出できる差 | そこからは判定できないこと |
|---|---|---|
| 構造 | TECHREQ-1 決済 SDK からの分離に対し、`canRefund` から SDK への直接参照を加えれば静的な依存の検査で検出できる | 直接依存の検査だけでは別の関数を介した間接依存は未確認 |
| 振る舞い | 受付条件は「残額以下」。例の実装は「残額未満」なので 4,000 円を拒否する。0 円・1 円・4,001 円では差が出ない | この四件では複数回の返金で残額の更新を誤る不具合を検出できない |
| 完全性 | 設計で必須とした `POST /refunds` が実装のルート一覧から消えた場合と、一覧に設計と対応しない入口が増えた場合を区別できる | 返金成功イベントと会計記録の対応が欠けても、実際に記帳を忘れたかは未確認 |
| 意味 | 4,000 円の拒否は「正の整数円で残額以内なら許可」とする BIZREQ-2 部分返金の許可への反例。4,001 円を許可してそのまま確定すれば累計 10,001 円となり、BIZREQ-1 過払い防止に反する | 過払い防止だけが決まった版では部分返金の許可は未規定。同額の拒否を違反とは判定できない。受付だけを調べても決済後の累計額は未確認 |
| 継続性 | 同額を許可するよう上限を直した後に PO が残額の全額返金だけを認めると決めたとする。実装が引き続き 1 円を許可すれば新版の要求への反例になる | コードの変更時だけ検査すると、要求だけが変わったときの違反を見逃す |

## 共通内部表現の要件候補

| 必要な情報 | 表現する関係 |
|---|---|
| 要求・設計の決定者、根拠、適用条件、版、確定か推定か | どの要求をどの規則が具体化するか。未規定の条件と決定済みの条件を区別する |
| 設計上の要素と必須・許可・禁止の関係、実装から抽出した要素と依存・経路、双方の列挙範囲と除外条件 | どの設計要素がどの実装箇所に対応するか。両方向から対応のない要素や関係をたどれる |
| 初期状態、入力の単位と範囲、操作順、期待する結果と状態遷移、守るべき性質 | どの条件から何を期待し、どの観測値で判定するか。実装からの予測と実行記録を区別する |
| 検証方法、保証の強さ、確認範囲、判定、反例と再現条件 | どの性質を何と照合したか。一致・反例・未確認を条件ごとに示し、LLM の指摘候補を区別する |
| 検証に使った要求・設計・コード・設定・対応規則・検査の版 | 各判定がどの入力に依存するか。変更前の根拠と再検証が必要な範囲をたどれる |

## 試作で確かめること

| 事例だけでは分からない点 | 返金の試作での確かめ方 |
|---|---|
| 入口や対応の漏れを実装漏れと区別できるか | 必須の入口の削除、別の入口の追加、対応だけの削除を個別に試す。意図して入れた差と報告を照合し、見逃し・誤検出・原因を絞れない件数を分ける |
| 一回の受付から複数回の返金まで検査を広げられるか | 残額 4,000 円から 1,000 円の返金を確定する。そこから別々に 3,000 円と 3,001 円を申請する。前者を拒否する上限の誤りと、後者を許可する残額の更新漏れを区別できるか調べる |
| 期待の根拠が欠けたときに誤って違反を報告しないか | BIZREQ-2 部分返金の許可が未規定の版と確定した版に同じ実装を使う。4,000 円の拒否を後者だけで反例とし、両版で過払いを検査できるか確かめる |
| 変更後も期待を独立に保てるか。人の負担はどれだけか | 上限の修正、要求だけの変更、検査対象の縮小を順に試す。反例の解消・発生と未確認への変化を追い、人が直した箇所数、確認時間、再検証時間を変更ごとに測る |

## 未決定の論点

判断を求める点は次の三つである。

| 判断すること | 推奨する案と理由 | 別の選択肢 |
|---|---|---|
| 最初の試作でどこまで照合するか | 静的な構造に加え、返金の入口から確定後の残額まで追う。受付の誤りと残額の更新漏れを分けて調べられる | 静的な構造に絞り、依存と入口の対応を先に検査する |
| 業務規則にどの強さを求めるか | 試した範囲での確認から始める。複数回の操作と変更後の再検証にかかる負担を先に測れる | 受付判定の金額の範囲を定め、その範囲で実装の証明まで求める |
| LLM 単独の判定をどう分類するか | 保証から外し調査候補とする。指摘がない場合と検査で一致した場合を区別できる | 保証に第四の区分を設け、誤検出と見逃しを測って採用条件を決める |

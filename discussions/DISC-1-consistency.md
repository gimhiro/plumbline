# DISC-1 整合性保証

[議論の現状](../REVIEW.md) ・ [概念モデルと用語](../concept/model.md) ・ [DISC-2 ビューの自動生成](DISC-2-view-generation.md)

大課題「③ 共通内部表現の構築」に属する論点である。

## 問い

**ソースコードと設計書が整合していることを、どのように機械的に保証できるか。**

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

2026-12-30 に一次資料で確認した。確認した版は ArchUnit 1.5.1、Spring Modulith 2.2.0、ShardStore の論文（SOSP 2021）である。ShardStore の現状は確認していない。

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

三つの事例とも、実装が上位の業務要求を満たすかという「意味」の検証は資料に記載がない。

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

## 未決定の論点

- 個別の技術を組み合わせたとき、一般的なアプリケーションのどこまでをどの強さで保証できるか。
- 「意味」の検証に必要な業務要求をどう用意するか。要求の特定は大課題①で扱うため、この論点では別に前提を決める必要がある。

## この論点から得るもの

検証に必要な表現能力を明らかにし、共通内部表現の要件に使う。

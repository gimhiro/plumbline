# Plumbline ｜ AI Coding 時代の設計書を再設計する

AI が一晩で数十件の変更を加えた翌朝に開発者は業務の変更内容と未確認の範囲を説明できるだろうか。PO から仕様の理由を質問されたときに、当時の目的と委任の条件を確認できるだろうか。

Plumbline の目標は、**人の意思から実装・検証までを追跡できる共通の根拠から、仕様書・設計書・学習資料・意思決定に必要な説明を生成すること**である。一つの判断は一度だけ管理する。AI Agent には探索・変更・検証に必要な情報を渡す。

初めて読むときは[概要と読む順番](concept/README.md)から始める。議論の経緯は[議論](discussions/README.md)に、事例と出典は[調査資料](research/README.md)にある。

## 概念モデル

五つの要素の間に四つの大課題がある。図の「原始情報」は③で実装と照合する要望・制約や、判断の根拠・観測記録などをまとめて指す。

```mermaid
flowchart LR
    subgraph S["原始情報"]
        B["要望・制約"]
        R["判断の根拠・観測記録など"]
    end
    A["発言・反応"] -->|"① 要望・制約の特定"| B
    B -->|"② 実現"| C["実装"]
    B --> Build("③ 共通内部表現の構築")
    C --> Build
    R --> Build
    Build --> M["共通内部表現"]
    M -->|"④ ビュー生成"| V["ビュー"]
```

### 五つの要素

| 要素 | 説明 | 詳しい文書 |
|---|---|---|
| 発言・反応 | PO・開発者の発言、試作への反応、業務資料など | [対象とする情報](concept/model.md#対象とする情報) |
| 要望・制約 | PO・開発者が期待する結果と実装時の必須条件 | [用語別の説明内容](concept/model.md#用語別の説明内容) |
| 実装 | 対象版の動作を規定するコードや設定 | [対象とする情報](concept/model.md#対象とする情報) |
| 共通内部表現 | 期待・実態・検証の根拠とその関係を形式的に表現した情報。データ構造は未決定 | [共通内部表現の条件](concept/model.md#共通内部表現の条件) |
| ビュー | 共通内部表現・ロール・目的から決まる文書や開発コンテキスト | [ロールごとに必要な情報](concept/roles.md) ・ [文書の構成方法](concept/4-view-generation/documents.md) ・ [標準の文書一覧](research/document-list.md) |

### 四つの大課題

③と④は完全に自動で行い、人が書く項目も確かめる工程も置かない。コードから取れない情報は、②で生まれた時点で共通内部表現に保持する。詳しくは[四つの処理と入出力](concept/model.md#四つの処理と入出力)に示す。

| 大課題 | 説明 | 詳しい文書 |
|---|---|---|
| ① 要望・制約の特定 | 発言や反応から何を特定し、記録する必要があるかを決める。推定した内容は PO などの了承を得てから次に渡す | [① 要望・制約の特定](concept/1-requirements.md)（未着手） |
| ② 実現 | ほかの三つとの整合性を維持しながら開発する。コードから取れない情報もここで保持する | [② 実現](concept/2-realization.md)（未着手） |
| ③ 共通内部表現の構築 | ソースコードから情報を自動で取り出す。要望・制約や判断に基づく期待を対象版の実装と結び、何をどこまで検証したかを示す | [共通内部表現の構築](concept/3-internal-representation/README.md) ・ [コードからの抽出](concept/3-internal-representation/source-extraction.md) ・ [サンプルプロジェクトでの検証](discussions/3-internal-representation/DISC-1-consistency.md#サンプルプロジェクトでの検証) ・ [DISC-1 整合性保証](discussions/3-internal-representation/DISC-1-consistency.md) ・ [DISC-3 共通内部表現の単位と対応付け](discussions/3-internal-representation/DISC-3-representation-units.md) ・ [DISC-4 コードからの自動抽出](discussions/3-internal-representation/DISC-4-code-extraction.md) |
| ④ ビュー生成 | 共通内部表現からビューの定義に従って各種文書をプログラムで成形する | [ビュー生成の方法](concept/4-view-generation/README.md) ・ [判定閾値の例](discussions/4-view-generation/DISC-2-view-generation.md#判定閾値の例) ・ [DISC-2 ビューの自動生成](discussions/4-view-generation/DISC-2-view-generation.md) |

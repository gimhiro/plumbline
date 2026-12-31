# AGENTS.md

Plumbline は、人の意思から実装・検証までを追跡できる共通の根拠から仕様書・設計書・学習資料を生成する方法を検討する R&D プロジェクト。現在は概念設計の段階にある。

`agent-docs/local.md` があれば最初に読む。

## 文書の構成

- 目的、概念モデルの図、各部分の詳しい文書へのリンク: `README.md`
- 現在地: `concept/`。読む順番は `concept/README.md` にある。背景・概念モデル・ロールに続けて、四つの大課題を番号順に置く
- 論点ごとの問い、考え、案、未決定の点: `discussions/<大課題>/`
- 事例調査、標準の文書一覧、出典: `research/`
- 具体例: `examples/`

議論で決まった内容は `concept/` に書き、案と経緯は `discussions/` に残す。作業に関係する大課題の文書だけを読む。

## ID の規則

ID は `種類名-連番` の形式で、文書・報告・PR では必ず「ID + 名前」の組で書く。ID は対象を指すため、名前は内容を伝えるために使う。

- 種類名は 3 文字以上の大文字の英字とし、読んで種類が分かる語か略語にする。
- 連番は種類ごとに定義した順で 1 から始め、0 で桁を埋めない。
- 名前や掲載順を変更しても ID は維持し、欠番は再利用しない。
- ファイル名は `DISC-1-consistency.md` のように ID と英語の短い名前を組にする。
- 図や JSON の値のように ID だけを置く場合は、同じ文書に名前との対応を書く。

| 種類名 | 種類 | 例 |
|---|---|---|
| `DISC` | 論点 | [DISC-1 整合性保証](discussions/3-internal-representation/DISC-1-consistency.md) |
| `BIZREQ` | 業務要求 | [BIZREQ-1 過払い防止](examples/refund.md) |
| `TECHREQ` | 技術要求 | [TECHREQ-1 決済 SDK からの分離](examples/refund.md) |

新しい種類が必要になった場合は、使う前にこの表へ追加する。

`DISCUSSION`・`TEST`・`TOPIC` は新しい論点や試験の種類名に使わない。

## 変更の進め方

- 共有ブランチは `develop`。`develop` と `main` へ直接 push せず、PR で提出する。
- `origin/develop` から自分のブランチを作る。push するブランチの名前は `<GitHub のユーザー名>/<英語の短い名前>` とする。
- 提出の前に `origin/develop` の最新と同期する。PR の merge はメンテナーが行う。
- PR の題名、本文、commit message に、個人の作業管理の番号（`TASK` など）を書かない。
- 議論の結論はリポジトリの文書に書く。未回答の論点を承認済みとして扱わない。
- 秘密情報と個人環境のパスを commit しない。

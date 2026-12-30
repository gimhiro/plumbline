# AGENTS.md

Plumbline は、人の意思から実装・検証までを追跡できる共通の根拠から仕様書・設計書・学習資料を生成する方法を検討する R&D プロジェクト。現在は概念設計の段階にある。

`agent-docs/local.md` があれば最初に読む。

## 文書の構成

- 全体と読む順序: `README.md`
- 議論の現状と未決定の論点: `REVIEW.md`
- 概念モデルと用語: `concept/`
- 論点: `discussions/`
- 具体例: `examples/`
- 経緯と旧論点: `history.md`

論点・要求・試験の ID は `README.md` の「ID の規則」に従い、文書・報告・PR では「ID + 名前」の組で書く。

## 変更の進め方

- 共有ブランチは `develop`。`develop` と `main` へ直接 push せず、PR で提出する。
- `origin/develop` から自分のブランチを作る。push するブランチの名前は `<GitHub のユーザー名>/<英語の短い名前>` とする。
- 提出の前に `origin/develop` の最新と同期する。PR の merge はメンテナーが行う。
- PR の題名、本文、commit message に、個人の作業管理の番号（`TASK` など）を書かない。
- 議論の結論はリポジトリの文書に書く。未回答の論点を承認済みとして扱わない。
- 秘密情報と個人環境のパスを commit しない。

# サブ議論の再開用索引

[全体](../README.md) ・ [実装までの順序](../main/DISCUSSION005-roadmap.md)

[概念設計](../concept/README.md) からロール別の目的と設計書の体系をたどれる。以下は論点 ID 順の索引。サブ議論は、個別テーマを再開したときに元の問題意識を取り戻せるよう、反例と終了条件を残す。

## 親論点から探す

各子論点の結論を最初に反映する場所を親とする。複数の議論に影響する場合は関連先からも同じ子論点に移動できる。

### [DISCUSSION001 意思と原始情報](../main/DISCUSSION001-intent.md)

- [DISCUSSION001-SUB001 意思の粒度と Skill](DISCUSSION001-SUB001-intent-skill.md) — 手段と目的を取り違える例が出たときに再開。
- [DISCUSSION001-SUB002 AI の判断と権限](DISCUSSION001-SUB002-agent.md) — 制約を守った設計変更をどこまで許すか迷うときに再開。 関連　[DISCUSSION004 整合性の検証](../main/DISCUSSION004-evidence.md)
- [DISCUSSION001-SUB003 背景と潜在要求](DISCUSSION001-SUB003-context.md) — 一般的には妥当な設計が、個別の業務背景と衝突するときに再開。

### [DISCUSSION002 SysML v2 の採用範囲](../main/DISCUSSION002-sysml.md)

- [DISCUSSION002-SUB001 形式化と証明](DISCUSSION002-SUB001-formal.md) — 業務の意味や例外が表せないときに再開。

### [DISCUSSION003 関心と表示内容](../main/DISCUSSION003-views.md)

- [DISCUSSION003-SUB001 コードコメント](DISCUSSION003-SUB001-comments.md) — コード中にしか根拠がないときに再開。 関連　[DISCUSSION001 意思と原始情報](../main/DISCUSSION001-intent.md)
- [DISCUSSION003-SUB002 業務シミュレーション](DISCUSSION003-SUB002-simulation.md) — 表だけでは例外順序の合意が難しいときに再開。

### [DISCUSSION004 整合性の検証](../main/DISCUSSION004-evidence.md)

- [DISCUSSION004-SUB001 グラフの完全性と運用](DISCUSSION004-SUB001-graph.md) — 解析・再生成の負荷や漏れが増えたときに再開。 関連　[DISCUSSION002 SysML v2 の採用範囲](../main/DISCUSSION002-sysml.md)

### [DISCUSSION005 実装計画と評価](../main/DISCUSSION005-roadmap.md)

- [DISCUSSION005-SUB001 開発者の理解](DISCUSSION005-SUB001-understanding.md) — 全体像と重要な差分の把握、役割別の理解要件と学習資料を検討するときに参照。 関連　[DISCUSSION003 関心と表示内容](../main/DISCUSSION003-views.md)

### [DISCUSSION006 試作と事前設計](../main/DISCUSSION006-design.md)

既存の関連論点　[背景と潜在要求](DISCUSSION001-SUB003-context.md) ・ [AI の判断と権限](DISCUSSION001-SUB002-agent.md) ・ [開発者の理解](DISCUSSION005-SUB001-understanding.md)

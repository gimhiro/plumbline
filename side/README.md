# サブ議論の再開用索引

[全体](../README.md) ・ [実装までの順序](../main/DISCUSSION005-roadmap.md)

ロール別の目的と設計書の体系は [概念設計](../concept/README.md) に記載している。この索引は論点 ID 順に並べている。サブ議論には反例と終了条件を記録し、個別のテーマを再開するときに当初の問題意識を確認できるようにする。

## 親論点別の一覧

各子論点の結論を最初に反映する論点を親論点とする。複数の議論に影響する子論点は関連論点からも参照できる。

### [DISCUSSION001 意思と原始情報](../main/DISCUSSION001-intent.md)

- [DISCUSSION001-SUB001 意思の粒度と Skill](DISCUSSION001-SUB001-intent-skill.md) — 手段と目的を混同した例を確認したときに再開する。
- [DISCUSSION001-SUB002 AI の判断と権限](DISCUSSION001-SUB002-agent.md) — 制約を満たす設計変更の許可範囲を判断できないときに再開する。関連　[DISCUSSION004 整合性の検証](../main/DISCUSSION004-evidence.md)
- [DISCUSSION001-SUB003 背景と潜在要求](DISCUSSION001-SUB003-context.md) — 一般的には妥当な設計が個別の業務背景と矛盾するときに再開する。

### [DISCUSSION002 SysML v2 の採用範囲](../main/DISCUSSION002-sysml.md)

- [DISCUSSION002-SUB001 形式化と証明](DISCUSSION002-SUB001-formal.md) — 業務の意味や例外を表現できないときに再開する。

### [DISCUSSION003 関心と表示内容](../main/DISCUSSION003-views.md)

- [DISCUSSION003-SUB001 コードコメント](DISCUSSION003-SUB001-comments.md) — コード中にしか根拠がないときに再開する。関連　[DISCUSSION001 意思と原始情報](../main/DISCUSSION001-intent.md)
- [DISCUSSION003-SUB002 業務シミュレーション](DISCUSSION003-SUB002-simulation.md) — 表だけでは例外の順序について合意が難しいときに再開する。

### [DISCUSSION004 整合性の検証](../main/DISCUSSION004-evidence.md)

- [DISCUSSION004-SUB001 グラフの完全性と運用](DISCUSSION004-SUB001-graph.md) — 解析と再生成の負荷や抽出対象の欠落が増えたときに再開する。関連　[DISCUSSION002 SysML v2 の採用範囲](../main/DISCUSSION002-sysml.md)

### [DISCUSSION005 実装計画と評価](../main/DISCUSSION005-roadmap.md)

- [DISCUSSION005-SUB001 開発者の理解](DISCUSSION005-SUB001-understanding.md) — 全体像と重大な差分の把握・役割別の理解要件・学習資料を検討するときに参照する。関連　[DISCUSSION003 関心と表示内容](../main/DISCUSSION003-views.md)

### [DISCUSSION006 試作と事前設計](../main/DISCUSSION006-design.md)

既存の関連論点　[背景と潜在要求](DISCUSSION001-SUB003-context.md) ・ [AI の判断と権限](DISCUSSION001-SUB002-agent.md) ・ [開発者の理解](DISCUSSION005-SUB001-understanding.md)

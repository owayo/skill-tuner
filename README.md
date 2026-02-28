# skill-tuner

Claude Code スキルの品質を評価・改善するための Rust CLI ツール。

## 機能

- **review** — eval set をインタラクティブに確認・編集できる HTML を生成
- **validate** — SKILL.md の構造・frontmatter を検証
- **list** — インストール済みスキル一覧を表示
- **generate** — eval set 自動生成（未実装）
- **bench** — with/without スキルベンチマーク（未実装）

## インストール

```bash
cargo install --path .
```

## 使い方

```bash
# スキル一覧を表示
skill-tuner list

# スキル構造を検証
skill-tuner validate --skill ~/.claude/skills/astro-sight

# eval set レビュー HTML を生成してブラウザで開く
skill-tuner review --skill ~/.claude/skills/astro-sight --open

# eval set JSON を指定して生成
skill-tuner review --skill ~/.claude/skills/astro-sight --evals path/to/evals.json

# 出力先を指定
skill-tuner review --skill ~/.claude/skills/astro-sight -o /tmp/review.html
```

## Eval Set JSON フォーマット

```json
{
  "skill_name": "astro-sight",
  "description": "Eval set for trigger validation",
  "version": "1.0",
  "queries": [
    {
      "id": 1,
      "query": "コールグラフを見せて",
      "should_trigger": true,
      "category": "call-graph",
      "notes": "core use case"
    }
  ]
}
```

## ライセンス

MIT

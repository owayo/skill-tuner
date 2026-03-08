# skill-tuner

Claude Code スキルの品質を評価・改善するための Rust CLI ツール。

## プロジェクト構造

```
src/
├── main.rs           # CLI エントリポイント、サブコマンドディスパッチ
├── cli.rs            # clap derive サブコマンド定義
├── skill/
│   ├── mod.rs
│   ├── loader.rs     # SKILL.md パーサー (YAML frontmatter + body)
│   └── validator.rs  # スキル構造バリデーション
├── eval/
│   ├── mod.rs
│   ├── store.rs      # eval set JSON 読み書き (標準/レガシー形式対応)
│   ├── generator.rs  # スタブ (クエリ生成は AI エージェント側で実行)
│   └── scorer.rs     # スタブ
├── html/
│   ├── mod.rs        # render_template() / HTML・inline script用エスケープ
│   ├── review.rs     # eval set レビュー HTML 生成
│   └── report.rs     # ベンチ結果レポート HTML 生成
└── benchmark/
    ├── mod.rs
    └── runner.rs     # ベンチ結果ロードと集計（accuracy/confusion matrix）
templates/
├── review.html       # インタラクティブレビュー画面 (include_str! で埋め込み)
└── report.html       # ベンチマークレポート画面
```

## ビルド・テスト

```bash
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## 設計方針

- **クエリ生成は AI エージェント側**: skill-tuner 自体は eval set JSON を受け取って HTML を生成するだけ。クエリの生成は Claude Code の AI エージェントが SKILL.md を読んで行う
- **スキル連携**: `~/.claude/skills/skill-tuner/SKILL.md` / `~/.codex/skills/skill-tuner/SKILL.md` が AI エージェントにワークフローを指示
- HTML テンプレートは `templates/` に配置し、`include_str!()` でコンパイル時埋め込み
- プレースホルダは `{{PLACEHOLDER}}` 形式で `html::render_template()` が **1パス置換** する（置換後の値は再展開しない）
- テンプレートへの埋め込み値は、文脈（HTMLテキスト / inline script JSON）に応じてエスケープして扱う
- eval set JSON は標準形式 (`queries` フィールド) とレガシー形式 (`evals` フィールド) の両方をサポート

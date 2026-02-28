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
│   ├── mod.rs        # render_template() ヘルパー
│   ├── review.rs     # eval set レビュー HTML 生成
│   └── report.rs     # スタブ
└── benchmark/
    ├── mod.rs
    └── runner.rs     # スタブ
templates/
├── review.html       # インタラクティブレビュー画面 (include_str! で埋め込み)
└── report.html       # ベンチマークレポートスタブ
```

## ビルド・テスト

```bash
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## 設計方針

- **クエリ生成は AI エージェント側**: skill-tuner 自体は eval set JSON を受け取って HTML を生成するだけ。クエリの生成は Claude Code の AI エージェントが SKILL.md を読んで行う
- **スキル連携**: `~/.claude/skills/skill-tuner/SKILL.md` が AI エージェントにワークフローを指示
- HTML テンプレートは `templates/` に配置し、`include_str!()` でコンパイル時埋め込み
- プレースホルダは `{{PLACEHOLDER}}` 形式で `html::render_template()` で置換
- eval set JSON は標準形式 (`queries` フィールド) とレガシー形式 (`evals` フィールド) の両方をサポート

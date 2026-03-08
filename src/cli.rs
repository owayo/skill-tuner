use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "skill-tuner",
    version,
    about = "Claude Code skill evaluation and tuning CLI"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// eval set の対話型レビュー HTML を生成する
    Review {
        /// スキルディレクトリ（`SKILL.md` を含む）へのパス
        #[arg(long)]
        skill: PathBuf,

        /// eval set JSON ファイルへのパス
        #[arg(long)]
        evals: Option<PathBuf>,

        /// 出力 HTML ファイルパス
        #[arg(long, short)]
        output: Option<PathBuf>,

        /// 生成した HTML をブラウザで開く
        #[arg(long)]
        open: bool,
    },

    /// `SKILL.md` から eval set を自動生成（未実装）
    Generate {
        /// スキルディレクトリへのパス
        #[arg(long)]
        skill: PathBuf,

        /// 出力 JSON ファイルパス
        #[arg(long, short)]
        output: Option<PathBuf>,
    },

    /// スキル構造と `SKILL.md` を検証する
    Validate {
        /// スキルディレクトリへのパス
        #[arg(long)]
        skill: PathBuf,
    },

    /// bench 結果 JSON からベンチマークレポートを生成する
    Bench {
        /// スキルディレクトリへのパス
        #[arg(long)]
        skill: PathBuf,

        /// bench 結果 JSON ファイルへのパス（AI エージェント生成）
        #[arg(long)]
        results: PathBuf,

        /// 出力 HTML ファイルパス
        #[arg(long, short)]
        output: Option<PathBuf>,

        /// 生成した HTML をブラウザで開く
        #[arg(long)]
        open: bool,
    },

    /// インストール済みスキルを一覧表示する
    List,

    /// CLI エージェントへ skill-tuner スキルをインストールする
    SkillInstall {
        /// 対象エージェント（`claude` または `codex`）
        agent: String,
    },
}

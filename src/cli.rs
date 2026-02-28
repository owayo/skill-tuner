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
    /// Generate interactive HTML review for eval set
    Review {
        /// Path to skill directory (containing SKILL.md)
        #[arg(long)]
        skill: PathBuf,

        /// Path to eval set JSON file
        #[arg(long)]
        evals: Option<PathBuf>,

        /// Output HTML file path
        #[arg(long, short)]
        output: Option<PathBuf>,

        /// Open generated HTML in browser
        #[arg(long)]
        open: bool,
    },

    /// Auto-generate eval set from SKILL.md (not yet implemented)
    Generate {
        /// Path to skill directory
        #[arg(long)]
        skill: PathBuf,

        /// Output JSON file path
        #[arg(long, short)]
        output: Option<PathBuf>,
    },

    /// Validate skill structure and SKILL.md
    Validate {
        /// Path to skill directory
        #[arg(long)]
        skill: PathBuf,
    },

    /// Run benchmark with/without skill (not yet implemented)
    Bench {
        /// Path to skill directory
        #[arg(long)]
        skill: PathBuf,

        /// Path to eval set JSON file
        #[arg(long)]
        evals: PathBuf,
    },

    /// List installed skills
    List,

    /// Install skill-tuner skill into a CLI agent
    SkillInstall {
        /// Target agent (currently only "claude" is supported)
        agent: String,
    },
}

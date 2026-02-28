mod benchmark;
mod cli;
mod eval;
mod html;
mod skill;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Review {
            skill,
            evals,
            output,
            open,
        } => cmd_review(skill, evals, output, open),
        Commands::Generate { skill, output } => cmd_generate(skill, output),
        Commands::Validate { skill } => cmd_validate(skill),
        Commands::Bench { skill, evals } => cmd_bench(skill, evals),
        Commands::List => cmd_list(),
        Commands::SkillInstall { agent } => cmd_skill_install(agent),
    }
}

fn cmd_review(
    skill_path: std::path::PathBuf,
    evals_path: Option<std::path::PathBuf>,
    output_path: Option<std::path::PathBuf>,
    open_browser: bool,
) -> Result<()> {
    let skill = skill::loader::load_skill(&skill_path)?;

    let eval_set = match evals_path {
        Some(path) => eval::store::load_eval_set(&path)?,
        None => {
            // Try default location: <skill_dir>/evals/evals.json
            let default_path = skill_path.join("evals").join("evals.json");
            if default_path.exists() {
                eval::store::load_eval_set(&default_path)?
            } else {
                anyhow::bail!(
                    "No eval set found for skill '{}'.\n\
                     Provide one with --evals <path>, or use the skill-tuner skill in Claude Code\n\
                     to auto-generate eval queries:\n\n\
                     skill-tuner review --skill {} --evals <generated.json> --open",
                    skill.frontmatter.name,
                    skill_path.display()
                );
            }
        }
    };

    let html_content = html::review::generate_review_html(&skill, &eval_set)?;

    let output = output_path.unwrap_or_else(|| {
        let filename = format!("skill-tuner-review-{}.html", skill.frontmatter.name);
        std::path::PathBuf::from("/tmp").join(filename)
    });

    std::fs::write(&output, &html_content)?;
    println!("Review HTML generated: {}", output.display());

    if open_browser {
        open::that(&output)?;
    }

    Ok(())
}

fn cmd_generate(
    _skill_path: std::path::PathBuf,
    _output_path: Option<std::path::PathBuf>,
) -> Result<()> {
    anyhow::bail!(
        "Local eval set generation is not supported.\n\
         Use the skill-tuner skill in Claude Code to generate eval queries."
    )
}

fn cmd_validate(skill_path: std::path::PathBuf) -> Result<()> {
    let skill = skill::loader::load_skill(&skill_path)?;
    let result = skill::validator::validate(&skill);

    if !result.errors.is_empty() {
        println!("Errors:");
        for err in &result.errors {
            println!("  ✗ {}", err);
        }
    }

    if !result.warnings.is_empty() {
        println!("Warnings:");
        for warn in &result.warnings {
            println!("  ⚠ {}", warn);
        }
    }

    if result.errors.is_empty() && result.warnings.is_empty() {
        println!(
            "✓ Skill '{}' passed all validations.",
            skill.frontmatter.name
        );
    }

    if !result.errors.is_empty() {
        std::process::exit(1);
    }

    Ok(())
}

fn cmd_bench(_skill_path: std::path::PathBuf, _evals_path: std::path::PathBuf) -> Result<()> {
    anyhow::bail!(
        "bench command is not yet implemented.\n\
         This will run with/without skill benchmarks on eval set queries."
    )
}

const BUNDLED_SKILL_MD: &str = include_str!("../skills/SKILL.md");

fn cmd_skill_install(agent: String) -> Result<()> {
    let agent_dir = match agent.as_str() {
        "claude" => ".claude",
        "codex" => ".codex",
        _ => anyhow::bail!(
            "Unsupported agent: '{}'. Supported agents: claude, codex",
            agent
        ),
    };

    let skills_dir = dirs::home_dir()
        .ok_or_else(|| anyhow::anyhow!("Cannot determine home directory"))?
        .join(agent_dir)
        .join("skills")
        .join("skill-tuner");

    std::fs::create_dir_all(&skills_dir)?;

    let skill_md_path = skills_dir.join("SKILL.md");
    let exists = skill_md_path.exists();

    std::fs::write(&skill_md_path, BUNDLED_SKILL_MD)?;

    if exists {
        println!("Updated: {}", skill_md_path.display());
    } else {
        println!("Installed: {}", skill_md_path.display());
    }
    println!(
        "skill-tuner skill is now available in {}.\n\
         Try: \"eval set をレビューしたい\" or \"skill-tuner\"",
        agent
    );

    Ok(())
}

fn cmd_list() -> Result<()> {
    let skills_dir = dirs::home_dir()
        .ok_or_else(|| anyhow::anyhow!("Cannot determine home directory"))?
        .join(".claude")
        .join("skills");

    if !skills_dir.exists() {
        println!("No skills directory found at {}", skills_dir.display());
        return Ok(());
    }

    println!("{:<24} {:<8} Path", "Name", "Evals");
    println!("{}", "-".repeat(72));

    let mut entries: Vec<_> = std::fs::read_dir(&skills_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let skill_md = path.join("SKILL.md");
        if !skill_md.exists() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();

        let evals_dir = path.join("evals");
        let eval_count = if evals_dir.exists() {
            std::fs::read_dir(&evals_dir)
                .map(|rd| rd.filter_map(|e| e.ok()).count())
                .unwrap_or(0)
        } else {
            0
        };

        let display_path = format!("~/.claude/skills/{}/", name);
        println!("{:<24} {:<8} {}", name, eval_count, display_path);
    }

    Ok(())
}

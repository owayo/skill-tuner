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
        Commands::Bench {
            skill,
            results,
            output,
            open,
        } => cmd_bench(skill, results, output, open),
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
            // 既定の場所: <skill_dir>/evals/evals.json を試す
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

fn cmd_bench(
    skill_path: std::path::PathBuf,
    results_path: std::path::PathBuf,
    output_path: Option<std::path::PathBuf>,
    open_browser: bool,
) -> Result<()> {
    let skill = skill::loader::load_skill(&skill_path)?;
    let results = benchmark::runner::load_bench_results(&results_path)?;
    let summary = benchmark::runner::compute_summary(&results);

    // 集計結果を標準出力へ表示
    let acc_pct = (summary.accuracy * 100.0).round() as u32;
    println!(
        "Bench: {} — Accuracy: {}% ({}/{})",
        skill.frontmatter.name, acc_pct, summary.passed, summary.total
    );
    if summary.failed > 0 {
        println!(
            "  TP:{} TN:{} FP:{} FN:{}",
            summary.true_positive,
            summary.true_negative,
            summary.false_positive,
            summary.false_negative
        );
        for f in &summary.failures {
            println!(
                "  FAIL #{}: expected={} actual={} — {}",
                f.id,
                f.expected,
                f.actual,
                f.query.chars().take(60).collect::<String>()
            );
        }
    }

    let html_content =
        html::report::generate_report_html(&skill.frontmatter.name, &results, &summary)?;

    let output = output_path.unwrap_or_else(|| {
        let filename = format!("skill-tuner-bench-{}.html", skill.frontmatter.name);
        std::path::PathBuf::from("/tmp").join(filename)
    });

    std::fs::write(&output, &html_content)?;
    println!("Bench report: {}", output.display());

    if open_browser {
        open::that(&output)?;
    }

    Ok(())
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
    let home =
        dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Cannot determine home directory"))?;
    let roots = [
        ("claude", ".claude", home.join(".claude").join("skills")),
        ("codex", ".codex", home.join(".codex").join("skills")),
    ];

    println!("{:<8} {:<24} {:<8} Path", "Agent", "Name", "Evals");
    println!("{}", "-".repeat(88));

    let mut found_any = false;

    for (agent_name, agent_dir, skills_dir) in roots {
        if !skills_dir.exists() {
            continue;
        }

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

            let display_path = format!("~/{}/skills/{}/", agent_dir, name);
            println!(
                "{:<8} {:<24} {:<8} {}",
                agent_name, name, eval_count, display_path
            );
            found_any = true;
        }
    }

    if !found_any {
        println!("No installed skills found under ~/.claude/skills or ~/.codex/skills");
    }

    Ok(())
}

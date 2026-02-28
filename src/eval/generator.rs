use anyhow::Result;

/// Stub for local eval set generation.
///
/// Actual query generation should be done by the AI agent (Claude Code) using the
/// skill-tuner skill, which reads SKILL.md and generates realistic eval queries.
#[allow(dead_code)]
pub fn generate_eval_set() -> Result<()> {
    anyhow::bail!(
        "Local eval set generation is not supported.\n\
         Use the skill-tuner skill in Claude Code to generate eval queries,\n\
         or provide an eval set JSON via --evals."
    )
}

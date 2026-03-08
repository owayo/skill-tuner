use anyhow::Result;

/// ローカル eval set 生成のスタブ実装。
///
/// 実際のクエリ生成は AI エージェント（Claude Code）が skill-tuner スキルを
/// 使って `SKILL.md` を読み取り、実運用に近い eval クエリを生成する前提。
#[allow(dead_code)]
pub fn generate_eval_set() -> Result<()> {
    anyhow::bail!(
        "Local eval set generation is not supported.\n\
         Use the skill-tuner skill in Claude Code to generate eval queries,\n\
         or provide an eval set JSON via --evals."
    )
}

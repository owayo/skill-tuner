use crate::eval::store::EvalSet;
use crate::skill::loader::Skill;
use anyhow::Result;

const TEMPLATE: &str = include_str!("../../templates/review.html");

pub fn generate_review_html(skill: &Skill, eval_set: &EvalSet) -> Result<String> {
    let eval_data = serde_json::to_string(&eval_set.queries)?;

    let generated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let html = super::render_template(
        TEMPLATE,
        &[
            ("{{SKILL_NAME}}", &skill.frontmatter.name),
            ("{{SKILL_DESCRIPTION}}", &skill.frontmatter.description),
            ("{{EVAL_DATA}}", &eval_data),
            ("{{GENERATED_AT}}", &generated_at),
        ],
    );

    Ok(html)
}

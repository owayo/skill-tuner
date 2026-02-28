use crate::eval::store::EvalSet;
use crate::skill::loader::Skill;
use anyhow::Result;

const TEMPLATE: &str = include_str!("../../templates/review.html");

pub fn generate_review_html(skill: &Skill, eval_set: &EvalSet) -> Result<String> {
    let eval_data = serde_json::to_string(&eval_set.queries)?;

    let generated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // Escape for JS string literal and HTML attribute contexts
    let js_safe_description = skill
        .frontmatter
        .description
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "");

    let html = super::render_template(
        TEMPLATE,
        &[
            ("{{SKILL_NAME}}", &skill.frontmatter.name),
            ("{{SKILL_DESCRIPTION_JS}}", &js_safe_description),
            ("{{SKILL_DESCRIPTION}}", &skill.frontmatter.description),
            ("{{EVAL_DATA}}", &eval_data),
            ("{{GENERATED_AT}}", &generated_at),
        ],
    );

    Ok(html)
}

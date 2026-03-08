use crate::eval::store::EvalSet;
use crate::skill::loader::Skill;
use anyhow::Result;

const TEMPLATE: &str = include_str!("../../templates/review.html");

pub fn generate_review_html(skill: &Skill, eval_set: &EvalSet) -> Result<String> {
    let eval_data = super::escape_json_for_inline_script(serde_json::to_string(&eval_set.queries)?);
    let skill_name_html = super::escape_html(&skill.frontmatter.name);
    let skill_name_js =
        super::escape_json_for_inline_script(serde_json::to_string(&skill.frontmatter.name)?);
    let skill_description_html = super::escape_html(&skill.frontmatter.description);
    let skill_description_js = super::escape_json_for_inline_script(serde_json::to_string(
        &skill.frontmatter.description,
    )?);

    let generated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let html = super::render_template(
        TEMPLATE,
        &[
            ("{{SKILL_NAME_HTML}}", &skill_name_html),
            ("{{SKILL_NAME_JS}}", &skill_name_js),
            ("{{SKILL_DESCRIPTION_HTML}}", &skill_description_html),
            ("{{SKILL_DESCRIPTION_JS}}", &skill_description_js),
            ("{{EVAL_DATA_JSON}}", &eval_data),
            ("{{GENERATED_AT}}", &generated_at),
        ],
    );

    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::store::{EvalSet, Query};
    use crate::skill::loader::{Skill, SkillFrontmatter};
    use std::path::PathBuf;

    #[test]
    fn test_generate_review_html_escapes_inline_script_payloads() {
        let payload = "</script><script>alert(1)</script>";
        let skill = Skill {
            frontmatter: SkillFrontmatter {
                name: payload.to_string(),
                description: payload.to_string(),
                allowed_tools: None,
                argument_hint: None,
            },
            body: String::new(),
            path: PathBuf::from("."),
        };
        let eval_set = EvalSet {
            skill_name: "x".to_string(),
            description: None,
            version: None,
            queries: vec![Query {
                id: 1,
                query: payload.to_string(),
                should_trigger: true,
                category: None,
                notes: None,
            }],
        };

        let html = generate_review_html(&skill, &eval_set).unwrap();

        assert!(!html.contains(payload));
        assert!(html.contains("<\\/script>"));
        assert!(html.contains("&lt;/script&gt;&lt;script&gt;alert(1)&lt;/script&gt;"));
    }
}

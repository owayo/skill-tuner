use crate::benchmark::runner::{BenchResults, BenchSummary};
use anyhow::Result;

const TEMPLATE: &str = include_str!("../../templates/report.html");

pub fn generate_report_html(
    skill_name: &str,
    results: &BenchResults,
    summary: &BenchSummary,
) -> Result<String> {
    let skill_name_html = super::escape_html(skill_name);
    let results_data =
        super::escape_json_for_inline_script(serde_json::to_string(&results.results)?);
    let summary_data = super::escape_json_for_inline_script(serde_json::to_string(summary)?);
    let generated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let html = super::render_template(
        TEMPLATE,
        &[
            ("{{SKILL_NAME_HTML}}", &skill_name_html),
            ("{{RESULTS_DATA_JSON}}", &results_data),
            ("{{SUMMARY_DATA_JSON}}", &summary_data),
            ("{{GENERATED_AT}}", &generated_at),
        ],
    );

    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::benchmark::runner::{compute_summary, BenchEntry, BenchResults};

    #[test]
    fn test_generate_report_html_escapes_inline_script_payloads() {
        let payload = "</script><script>alert(1)</script>";
        let results = BenchResults {
            skill_name: "test".to_string(),
            results: vec![BenchEntry {
                id: 1,
                query: payload.to_string(),
                should_trigger: true,
                actual_trigger: false,
                reasoning: Some(payload.to_string()),
                category: None,
            }],
        };
        let summary = compute_summary(&results);

        let html = generate_report_html(payload, &results, &summary).unwrap();

        assert!(!html.contains(payload));
        assert!(html.contains("<\\/script>"));
        assert!(html.contains("&lt;/script&gt;&lt;script&gt;alert(1)&lt;/script&gt;"));
    }
}

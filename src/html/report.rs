use crate::benchmark::runner::{BenchResults, BenchSummary};
use anyhow::Result;

const TEMPLATE: &str = include_str!("../../templates/report.html");

pub fn generate_report_html(
    skill_name: &str,
    results: &BenchResults,
    summary: &BenchSummary,
) -> Result<String> {
    let results_data = serde_json::to_string(&results.results)?;
    let summary_data = serde_json::to_string(summary)?;
    let generated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let html = super::render_template(
        TEMPLATE,
        &[
            ("{{SKILL_NAME}}", skill_name),
            ("{{RESULTS_DATA}}", &results_data),
            ("{{SUMMARY_DATA}}", &summary_data),
            ("{{GENERATED_AT}}", &generated_at),
        ],
    );

    Ok(html)
}

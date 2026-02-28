use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchResults {
    pub skill_name: String,
    pub results: Vec<BenchEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchEntry {
    pub id: u32,
    pub query: String,
    pub should_trigger: bool,
    pub actual_trigger: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BenchSummary {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub accuracy: f64,
    pub true_positive: usize,
    pub true_negative: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub failures: Vec<BenchFailure>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BenchFailure {
    pub id: u32,
    pub query: String,
    pub expected: bool,
    pub actual: bool,
    pub reasoning: Option<String>,
    pub category: Option<String>,
}

pub fn load_bench_results(path: &Path) -> Result<BenchResults> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read bench results: {}", path.display()))?;
    let results: BenchResults = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse bench results JSON: {}", path.display()))?;
    Ok(results)
}

pub fn compute_summary(results: &BenchResults) -> BenchSummary {
    let total = results.results.len();
    let mut passed = 0;
    let mut true_positive = 0;
    let mut true_negative = 0;
    let mut false_positive = 0;
    let mut false_negative = 0;
    let mut failures = Vec::new();

    for entry in &results.results {
        if entry.should_trigger == entry.actual_trigger {
            passed += 1;
            if entry.should_trigger {
                true_positive += 1;
            } else {
                true_negative += 1;
            }
        } else {
            if entry.actual_trigger {
                false_positive += 1;
            } else {
                false_negative += 1;
            }
            failures.push(BenchFailure {
                id: entry.id,
                query: entry.query.clone(),
                expected: entry.should_trigger,
                actual: entry.actual_trigger,
                reasoning: entry.reasoning.clone(),
                category: entry.category.clone(),
            });
        }
    }

    let accuracy = if total > 0 {
        (passed as f64) / (total as f64)
    } else {
        0.0
    };

    BenchSummary {
        total,
        passed,
        failed: total - passed,
        accuracy,
        true_positive,
        true_negative,
        false_positive,
        false_negative,
        failures,
    }
}

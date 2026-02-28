use anyhow::Result;

#[allow(dead_code)]
pub fn score_query(_query: &str, _description: &str) -> Result<f64> {
    anyhow::bail!("scoring is not yet implemented")
}

//! Serial phases count from cycle one. This is a heuristic, not a sandbox.
use super::*;
pub(super) fn instruction(cycle: u64, delay: u64) -> String {
    if delay == 0 {
        return String::new();
    }
    if cycle <= delay {
        return format!("Cycle {cycle} of {delay} serial cycles. Keep the measured workload single-threaded. Do not introduce threads, pools, parallel iterators or internally parallel libraries. Use algorithms, data layout, allocation reductions and SIMD where appropriate.");
    }
    "The serial phase is over. Safe multithreading is now allowed. Benchmark coarse parallel work where appropriate, retaining serial paths when faster. Include scheduling and merge costs.".to_string()
}
pub(crate) fn check(cycle: u64, delay: u64, additions: &str, deps: &[String]) -> Result<()> {
    if cycle == 0 || cycle > delay {
        return Ok(());
    }
    let parallel = regex::Regex::new(
        r"\b(?:rayon(?:_core)?|crossbeam(?:_utils)?|threadpool|std\s*::\s*thread|thread\s*::|spawn(?:_scoped|_blocking)?\s*\(|(?:into_)?par_(?:iter|chunks|sort|bridge)\w*\s*\(|tokio\s*::\s*(?:spawn|runtime))",
    )?;
    if parallel.is_match(additions)
        || deps.iter().any(|s| {
            matches!(
                s.as_str(),
                "rayon" | "rayon-core" | "threadpool" | "crossbeam" | "crossbeam-utils"
            )
        })
    {
        return Err(format!("Serial phase through cycle {delay}: parallel code detected").into());
    }
    Ok(())
}

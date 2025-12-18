use crate::statistics::ClassStatistics;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailedTest {
    pub expr: String,
    pub value_map: HashMap<String, serde_json::Value>,
    pub error_message: String,
}

/// Overall statistics across all complexity classes
pub struct OverallStats {
    pub total_expressions: usize,
    pub total_evaluations: usize,
    pub total_time_secs: f64,
    pub total_failures: usize,
}

/// Generate the test_timings.md report
pub fn generate_timings_report(
    mut stats: Vec<ClassStatistics>,
    overall: OverallStats,
) -> String {
    // Sort by complexity class (ascending)
    stats.sort_by_key(|s| s.complexity);

    let mut report = String::new();

    // Header
    report.push_str("# Load Test Results - sqlexpr-rust\n\n");

    // Overall statistics
    report.push_str("## Overall Statistics\n\n");
    report.push_str(&format!(
        "- **Total Expressions Evaluated**: {}\n",
        overall.total_expressions
    ));
    report.push_str(&format!(
        "- **Total Evaluations Executed**: {}\n",
        overall.total_evaluations
    ));
    report.push_str(&format!(
        "- **Total Execution Time**: {:.6} seconds ({:.4} minutes)\n",
        overall.total_time_secs,
        overall.total_time_secs / 60.0
    ));
    report.push_str(&format!(
        "- **Failed Evaluations**: {}\n\n",
        overall.total_failures
    ));

    // Results by complexity class
    report.push_str("## Results by Complexity Class\n\n");

    for stat in stats {
        report.push_str(&format!(
            "### Complexity Class {} ({} expressions)\n\n",
            stat.complexity, stat.unique_expressions
        ));

        // Timing table
        report.push_str("| Metric | Seconds | Minutes |\n");
        report.push_str("|--------|---------|---------|\\n");
        report.push_str(&format!(
            "| Total Time | {:.6} | {:.4} |\n",
            stat.total_time_secs, stat.total_time_mins
        ));
        report.push_str(&format!(
            "| Min Time | {:.6} | {:.4} |\n",
            stat.min_time_secs, stat.min_time_mins
        ));
        report.push_str(&format!(
            "| Max Time | {:.6} | {:.4} |\n",
            stat.max_time_secs, stat.max_time_mins
        ));
        report.push_str(&format!(
            "| Average Time | {:.6} | {:.4} |\n",
            stat.avg_time_secs, stat.avg_time_mins
        ));
        report.push_str(&format!(
            "| Std Deviation | {:.6} | - |\n\n",
            stat.stdev_secs
        ));

        // Additional details
        report.push_str(&format!(
            "- **Total Evaluations**: {}\n",
            stat.total_evaluations
        ));
        report.push_str(&format!(
            "- **Unique Expressions**: {}\n\n",
            stat.unique_expressions
        ));
    }

    // Footer
    report.push_str("---\n\n");
    report.push_str(&format!(
        "Generated: {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));

    report
}

/// Generate the failed_tests.md report
pub fn generate_failed_tests_report(failures: &[FailedTest]) -> String {
    let mut report = String::new();

    report.push_str("# Failed Expression Evaluations\n\n");
    report.push_str(&format!("Total failures: {}\n\n", failures.len()));

    for (i, failure) in failures.iter().enumerate() {
        report.push_str(&format!("## Failure {}\n\n", i + 1));

        report.push_str("**Expression:**\n");
        report.push_str("```\n");
        report.push_str(&failure.expr);
        report.push_str("\n```\n\n");

        report.push_str("**Value Map:**\n");
        report.push_str("```json\n");
        report.push_str(&serde_json::to_string_pretty(&failure.value_map).unwrap());
        report.push_str("\n```\n\n");

        report.push_str("**Error:**\n");
        report.push_str("```\n");
        report.push_str(&failure.error_message);
        report.push_str("\n```\n\n");

        report.push_str("---\n\n");
    }

    report.push_str(&format!(
        "Generated: {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));

    report
}

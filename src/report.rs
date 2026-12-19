//! Markdown report generation.

use crate::criteria::Criterion;
use crate::matrix::DecisionMatrix;
use crate::methods::ahp::AhpResult;
use crate::methods::saw::SawResult;
use crate::methods::topsis::TopsisResult;
use crate::ranking::{rank, Ranked};

/// A method-agnostic report that renders to Markdown.
///
/// A report always contains the method, a criteria table and a ranking table,
/// plus an optional list of computed values.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    /// Document title.
    pub title: String,
    /// Name of the method that produced the ranking.
    pub method: String,
    /// Optional remark rendered right below the method name.
    pub note: Option<String>,
    /// Criteria used by the method.
    pub criteria: Vec<Criterion>,
    /// Final ranking.
    pub ranking: Vec<Ranked>,
    /// Extra `(label, value)` pairs (distances, consistency measures, ...).
    pub computed: Vec<(String, String)>,
}

impl Report {
    /// Creates an empty report for a method.
    pub fn new(method: impl Into<String>) -> Self {
        let method = method.into();
        Self {
            title: format!("{method} report"),
            method,
            ..Self::default()
        }
    }

    /// Overrides the document title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Adds a remark below the method name.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Sets the criteria table.
    pub fn criteria(mut self, criteria: Vec<Criterion>) -> Self {
        self.criteria = criteria;
        self
    }

    /// Sets the ranking table.
    pub fn ranking(mut self, ranking: Vec<Ranked>) -> Self {
        self.ranking = ranking;
        self
    }

    /// Appends one computed `(label, value)` pair.
    pub fn computed(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.computed.push((label.into(), value.into()));
        self
    }

    /// Builds the report of a TOPSIS run.
    pub fn for_topsis(matrix: &DecisionMatrix, result: &TopsisResult) -> Self {
        let mut report = Report::new("TOPSIS")
            .title("TOPSIS - closeness coefficient ranking")
            .criteria(matrix.criteria.clone())
            .ranking(result.ranking.clone());
        for (index, criterion) in matrix.criteria.iter().enumerate() {
            report = report
                .computed(
                    format!("Ideal positive ({})", criterion.name),
                    format!("{:.6}", result.ideal_positive[index]),
                )
                .computed(
                    format!("Ideal negative ({})", criterion.name),
                    format!("{:.6}", result.ideal_negative[index]),
                );
        }
        for index in 0..matrix.alternative_count() {
            let name = &matrix.alternatives[index];
            report = report
                .computed(format!("D+ ({name})"), format!("{:.6}", result.separation_positive[index]))
                .computed(format!("D- ({name})"), format!("{:.6}", result.separation_negative[index]))
                .computed(format!("Ci ({name})"), format!("{:.6}", result.closeness[index]));
        }
        report
    }

    /// Builds the report of a SAW run.
    pub fn for_saw(matrix: &DecisionMatrix, result: &SawResult) -> Self {
        let mut report = Report::new("SAW")
            .title("SAW - weighted sum ranking")
            .criteria(matrix.criteria.clone())
            .ranking(result.ranking.clone());
        for index in 0..matrix.alternative_count() {
            let name = &matrix.alternatives[index];
            let normalized: Vec<String> = result.normalized[index]
                .iter()
                .map(|value| format!("{value:.6}"))
                .collect();
            report = report
                .computed(
                    format!("Normalized ({name})"),
                    normalized.join(", "),
                )
                .computed(
                    format!("Weighted score ({name})"),
                    format!("{:.6}", result.scores[index]),
                );
        }
        report
    }

    /// Builds the report of an AHP run.
    pub fn for_ahp(labels: &[String], result: &AhpResult) -> Self {
        let criteria: Vec<Criterion> = labels
            .iter()
            .zip(&result.weights)
            .map(|(name, weight)| Criterion::benefit(name.clone(), *weight))
            .collect();
        let ranking = rank(labels.iter().cloned().zip(result.weights.iter().copied()));
        Report::new("AHP")
            .title("AHP - priority weights")
            .note(
                "AHP produces priority weights; the benefit/cost column is not meaningful \
                 for this method and is shown for table consistency only.",
            )
            .criteria(criteria)
            .ranking(ranking)
            .computed("lambda max", format!("{:.6}", result.lambda_max))
            .computed("Consistency index (CI)", format!("{:.6}", result.consistency_index))
            .computed(
                "Consistency ratio (CR)",
                format!("{:.6}", result.consistency_ratio),
            )
            .computed(
                "Consistent (CR <= 0.1)",
                if result.is_consistent { "yes" } else { "no" },
            )
    }

    /// Renders the report as Markdown.
    pub fn to_markdown(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!("# {}\n\n", escape(&self.title)));
        output.push_str(&format!("**Method:** {}\n\n", escape(&self.method)));
        if let Some(note) = &self.note {
            output.push_str(&format!("> {}\n\n", escape(note)));
        }
        output.push_str("## Criteria\n\n");
        output.push_str("| # | Criterion | Weight | Type |\n|---|-----------|--------|------|\n");
        for (index, criterion) in self.criteria.iter().enumerate() {
            output.push_str(&format!(
                "| {} | {} | {:.4} | {} |\n",
                index + 1,
                escape(&criterion.name),
                criterion.weight,
                criterion.kind
            ));
        }
        output.push_str("\n## Ranking\n\n");
        output.push_str("| Rank | Alternative | Score |\n|------|-------------|-------|\n");
        for (index, item) in self.ranking.iter().enumerate() {
            output.push_str(&format!(
                "| {} | {} | {:.6} |\n",
                index + 1,
                escape(&item.alternative),
                item.score
            ));
        }
        if !self.computed.is_empty() {
            output.push_str("\n## Computed values\n\n| Metric | Value |\n|--------|-------|\n");
            for (label, value) in &self.computed {
                output.push_str(&format!("| {} | {} |\n", escape(label), escape(value)));
            }
        }
        output
    }
}

/// Escapes the characters that would break a Markdown table cell.
fn escape(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criteria::CriterionKind;

    fn sample_report() -> Report {
        Report::new("TOPSIS")
            .criteria(vec![
                Criterion::benefit("quality", 0.6),
                Criterion::cost("price", 0.4),
            ])
            .ranking(vec![
                Ranked {
                    alternative: "A2".to_string(),
                    score: 0.668,
                },
                Ranked {
                    alternative: "A1".to_string(),
                    score: 0.534,
                },
            ])
            .computed("D+ (A1)", "0.194666")
    }

    #[test]
    fn markdown_contains_every_section() {
        let markdown = sample_report().to_markdown();
        assert!(markdown.starts_with("# TOPSIS report\n"));
        assert!(markdown.contains("**Method:** TOPSIS"));
        assert!(markdown.contains("## Criteria"));
        assert!(markdown.contains("| 1 | quality | 0.6000 | benefit |"));
        assert!(markdown.contains("| 2 | price | 0.4000 | cost |"));
        assert!(markdown.contains("## Ranking"));
        assert!(markdown.contains("| 1 | A2 | 0.668000 |"));
        assert!(markdown.contains("## Computed values"));
        assert!(markdown.contains("| D+ (A1) | 0.194666 |"));
    }

    #[test]
    fn empty_report_has_tables_but_no_computed_section() {
        let markdown = Report::new("SAW").to_markdown();
        assert!(markdown.contains("## Criteria"));
        assert!(markdown.contains("## Ranking"));
        assert!(!markdown.contains("## Computed values"));
    }

    #[test]
    fn note_is_rendered_as_blockquote() {
        let markdown = Report::new("AHP").note("hello").to_markdown();
        assert!(markdown.contains("> hello"));
    }

    #[test]
    fn pipes_in_names_are_escaped() {
        let markdown = Report::new("TOPSIS")
            .criteria(vec![Criterion::new("a|b", 1.0, CriterionKind::Benefit)])
            .to_markdown();
        assert!(markdown.contains("a\\|b"));
    }
}

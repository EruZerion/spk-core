//! SAW - Simple Additive Weighting (weighted sum model).
//!
//! Steps implemented here:
//!
//! 1. Normalise every criterion:
//!    * benefit: `n_ij = x_ij / max_i(x_ij)`
//!    * cost:    `n_ij = min_i(x_ij) / x_ij`
//! 2. Score each alternative: `S_i = sum_j w_j * n_ij`.
//! 3. Rank descending.
//!
//! A zero denominator (a whole column of zeros, or a zero cost value) yields a
//! normalised value of `0.0` rather than a division by zero; the matrix stays
//! finite and the ranking stays defined.

use crate::error::SpkError;
use crate::matrix::DecisionMatrix;
use crate::ranking::{rank, Ranked};

/// Intermediate and final values of a SAW run.
#[derive(Debug, Clone, PartialEq)]
pub struct SawResult {
    /// Normalised matrix `n_ij`, in `[0, 1]` for non-negative input.
    pub normalized: Vec<Vec<f64>>,
    /// Weighted sum `S_i` per alternative.
    pub scores: Vec<f64>,
    /// Alternatives ordered by score, descending.
    pub ranking: Vec<Ranked>,
}

/// Runs SAW on a validated decision matrix.
pub fn saw(matrix: &DecisionMatrix) -> Result<SawResult, SpkError> {
    matrix.validate()?;
    let columns = matrix.criterion_count();
    let values = matrix.values();

    let mut column_max = vec![f64::NEG_INFINITY; columns];
    let mut column_min = vec![f64::INFINITY; columns];
    for row in values {
        for (column, value) in row.iter().enumerate() {
            if *value > column_max[column] {
                column_max[column] = *value;
            }
            if *value < column_min[column] {
                column_min[column] = *value;
            }
        }
    }

    let normalized: Vec<Vec<f64>> = values
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(column, value)| {
                    if matrix.criteria[column].kind.is_benefit() {
                        if column_max[column] == 0.0 {
                            0.0
                        } else {
                            value / column_max[column]
                        }
                    } else if *value == 0.0 {
                        0.0
                    } else {
                        column_min[column] / value
                    }
                })
                .collect()
        })
        .collect();

    let weights: Vec<f64> = matrix
        .criteria
        .iter()
        .map(|criterion| criterion.weight)
        .collect();
    let scores: Vec<f64> = normalized
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(column, value)| value * weights[column])
                .sum()
        })
        .collect();

    let ranking = rank(
        matrix
            .alternatives
            .iter()
            .cloned()
            .zip(scores.iter().copied()),
    );

    Ok(SawResult {
        normalized,
        scores,
        ranking,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criteria::Criterion;

    #[test]
    fn scores_match_hand_computation() {
        let matrix = DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string(), "A3".to_string()],
            vec![Criterion::benefit("c1", 0.6), Criterion::benefit("c2", 0.4)],
            vec![vec![4.0, 2.0], vec![3.0, 5.0], vec![2.0, 3.0]],
        )
        .unwrap();
        let result = saw(&matrix).unwrap();
        // A1: 0.6*1 + 0.4*0.4 = 0.76, A2: 0.6*0.75 + 0.4*1 = 0.85, A3: 0.6*0.5 + 0.4*0.6 = 0.54
        assert!((result.scores[0] - 0.76).abs() < 1e-12);
        assert!((result.scores[1] - 0.85).abs() < 1e-12);
        assert!((result.scores[2] - 0.54).abs() < 1e-12);
        let names: Vec<&str> = result.ranking.iter().map(|r| r.alternative.as_str()).collect();
        assert_eq!(names, vec!["A2", "A1", "A3"]);
    }

    #[test]
    fn cost_criterion_uses_min_over_value() {
        let matrix = DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string()],
            vec![Criterion::cost("price", 1.0), Criterion::benefit("quality", 1.0)],
            vec![vec![10.0, 5.0], vec![20.0, 5.0]],
        )
        .unwrap();
        let result = saw(&matrix).unwrap();
        assert!((result.normalized[0][0] - 1.0).abs() < 1e-12);
        assert!((result.normalized[1][0] - 0.5).abs() < 1e-12);
        assert_eq!(result.ranking[0].alternative, "A1");
    }

    #[test]
    fn zero_denominators_are_safe() {
        let matrix = DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string()],
            vec![Criterion::benefit("c1", 1.0), Criterion::cost("c2", 1.0)],
            vec![vec![0.0, 0.0], vec![0.0, 5.0]],
        )
        .unwrap();
        let result = saw(&matrix).unwrap();
        assert!(result.scores.iter().all(|score| score.is_finite()));
    }
}

//! TOPSIS - Technique for Order Preference by Similarity to Ideal Solution.
//!
//! Steps implemented here:
//!
//! 1. Vector normalisation: `r_ij = x_ij / sqrt(sum_i x_ij^2)`.
//! 2. Weighted matrix: `v_ij = w_j * r_ij`.
//! 3. Ideal solutions: `A+` takes the best value per criterion (max for
//!    benefit, min for cost), `A-` takes the worst.
//! 4. Separations: `D+_i = ||v_i - A+||`, `D-_i = ||v_i - A-||`.
//! 5. Closeness coefficient: `Ci = D- / (D+ + D-)`, then rank descending.

use crate::error::SpkError;
use crate::matrix::DecisionMatrix;
use crate::ranking::{rank, Ranked};

/// Intermediate and final values of a TOPSIS run.
#[derive(Debug, Clone, PartialEq)]
pub struct TopsisResult {
    /// Normalised matrix `r_ij`.
    pub normalized: Vec<Vec<f64>>,
    /// Weighted normalised matrix `v_ij`.
    pub weighted: Vec<Vec<f64>>,
    /// Ideal positive solution `A+` (one value per criterion).
    pub ideal_positive: Vec<f64>,
    /// Ideal negative solution `A-` (one value per criterion).
    pub ideal_negative: Vec<f64>,
    /// Separation from the ideal solution `D+`.
    pub separation_positive: Vec<f64>,
    /// Separation from the anti-ideal solution `D-`.
    pub separation_negative: Vec<f64>,
    /// Closeness coefficient `Ci` in `[0, 1]`.
    pub closeness: Vec<f64>,
    /// Alternatives ordered by `Ci`, descending.
    pub ranking: Vec<Ranked>,
}

/// Runs TOPSIS on a validated decision matrix.
pub fn topsis(matrix: &DecisionMatrix) -> Result<TopsisResult, SpkError> {
    matrix.validate()?;
    let rows = matrix.alternative_count();
    let columns = matrix.criterion_count();
    let values = matrix.values();

    // 1. Vector normalisation, column by column.
    let mut norms = vec![0.0; columns];
    for row in values {
        for (column, value) in row.iter().enumerate() {
            norms[column] += value * value;
        }
    }
    for norm in &mut norms {
        *norm = norm.sqrt();
    }
    let normalized: Vec<Vec<f64>> = values
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(column, value)| {
                    if norms[column] == 0.0 {
                        0.0
                    } else {
                        value / norms[column]
                    }
                })
                .collect()
        })
        .collect();

    // 2. Weighted normalised matrix.
    let weights: Vec<f64> = matrix.criteria.iter().map(|criterion| criterion.weight).collect();
    let weighted: Vec<Vec<f64>> = normalized
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(column, value)| value * weights[column])
                .collect()
        })
        .collect();

    // 3. Ideal positive and negative solutions.
    let mut ideal_positive = vec![0.0; columns];
    let mut ideal_negative = vec![0.0; columns];
    for column in 0..columns {
        let benefit = matrix.criteria[column].kind.is_benefit();
        let mut best = weighted[0][column];
        let mut worst = weighted[0][column];
        for row in weighted.iter().skip(1) {
            let value = row[column];
            if benefit {
                if value > best {
                    best = value;
                }
                if value < worst {
                    worst = value;
                }
            } else {
                if value < best {
                    best = value;
                }
                if value > worst {
                    worst = value;
                }
            }
        }
        // For a cost criterion "best" is the smallest value.
        ideal_positive[column] = best;
        ideal_negative[column] = worst;
    }

    // 4. Distances to both ideal solutions.
    let mut separation_positive = Vec::with_capacity(rows);
    let mut separation_negative = Vec::with_capacity(rows);
    for row in &weighted {
        let mut positive = 0.0;
        let mut negative = 0.0;
        for column in 0..columns {
            positive += (row[column] - ideal_positive[column]).powi(2);
            negative += (row[column] - ideal_negative[column]).powi(2);
        }
        separation_positive.push(positive.sqrt());
        separation_negative.push(negative.sqrt());
    }

    // 5. Closeness coefficient and ranking.
    let closeness: Vec<f64> = separation_positive
        .iter()
        .zip(&separation_negative)
        .map(|(positive, negative)| {
            let total = positive + negative;
            if total == 0.0 {
                0.0
            } else {
                negative / total
            }
        })
        .collect();

    let ranking = rank(
        matrix
            .alternatives
            .iter()
            .cloned()
            .zip(closeness.iter().copied()),
    );

    Ok(TopsisResult {
        normalized,
        weighted,
        ideal_positive,
        ideal_negative,
        separation_positive,
        separation_negative,
        closeness,
        ranking,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criteria::Criterion;

    fn example() -> DecisionMatrix {
        DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string(), "A3".to_string()],
            vec![Criterion::benefit("c1", 0.6), Criterion::benefit("c2", 0.4)],
            vec![vec![4.0, 2.0], vec![3.0, 5.0], vec![2.0, 3.0]],
        )
        .unwrap()
    }

    #[test]
    fn closeness_matches_hand_computation() {
        let result = topsis(&example()).unwrap();
        let expected = [0.533_734_961_6, 0.668_117_534_5, 0.201_043_262_5];
        for (actual, expected) in result.closeness.iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
        }
    }

    #[test]
    fn ranking_is_sorted_and_complete() {
        let result = topsis(&example()).unwrap();
        let names: Vec<&str> = result.ranking.iter().map(|r| r.alternative.as_str()).collect();
        assert_eq!(names, vec!["A2", "A1", "A3"]);
    }

    #[test]
    fn closeness_is_within_unit_interval() {
        let result = topsis(&example()).unwrap();
        assert!(result.closeness.iter().all(|value| (0.0..=1.0).contains(value)));
    }

    #[test]
    fn cost_criterion_flips_the_ideal() {
        let matrix = DecisionMatrix::from_rows(
            vec!["cheap".to_string(), "pricey".to_string()],
            vec![Criterion::cost("price", 0.5), Criterion::benefit("quality", 0.5)],
            vec![vec![10.0, 9.0], vec![90.0, 9.5]],
        )
        .unwrap();
        let result = topsis(&matrix).unwrap();
        assert_eq!(result.ranking[0].alternative, "cheap");
        // The ideal positive for the cost criterion is the smallest weighted value.
        assert_eq!(result.ideal_positive[0], result.weighted[0][0].min(result.weighted[1][0]));
    }

    #[test]
    fn all_zero_column_does_not_panic() {
        let matrix = DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string()],
            vec![Criterion::benefit("c1", 1.0), Criterion::benefit("c2", 1.0)],
            vec![vec![0.0, 1.0], vec![0.0, 2.0]],
        )
        .unwrap();
        let result = topsis(&matrix).unwrap();
        assert_eq!(result.normalized[0][0], 0.0);
        assert_eq!(result.ranking.len(), 2);
    }
}

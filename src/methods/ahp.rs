//! AHP - Analytic Hierarchy Process priority weights and consistency.
//!
//! Given an `n x n` pairwise comparison matrix `A` (Saaty's 1-9 scale):
//!
//! 1. Geometric mean of every row: `g_i = (prod_j a_ij)^(1/n)`.
//! 2. Priority weights: `w_i = g_i / sum_k g_k`.
//! 3. Consistency: `lambda_max = mean_i((A w)_i / w_i)`,
//!    `CI = (lambda_max - n) / (n - 1)`, `CR = CI / RI(n)`.
//!
//! A matrix is usually accepted when `CR <= 0.1`.

use crate::error::SpkError;

/// Saaty's random consistency index for `n = 1..=10`.
pub const RANDOM_INDEX: [f64; 10] = [0.0, 0.0, 0.58, 0.90, 1.12, 1.24, 1.32, 1.41, 1.45, 1.49];

/// Threshold below which a pairwise matrix is considered consistent.
pub const CONSISTENCY_THRESHOLD: f64 = 0.1;

/// Priority weights and consistency measures of an AHP run.
#[derive(Debug, Clone, PartialEq)]
pub struct AhpResult {
    /// Priority weights, summing to one.
    pub weights: Vec<f64>,
    /// Principal eigenvalue estimate.
    pub lambda_max: f64,
    /// Consistency index `CI`.
    pub consistency_index: f64,
    /// Consistency ratio `CR` (zero when `RI` is zero).
    pub consistency_ratio: f64,
    /// `true` when `CR <= 0.1`.
    pub is_consistent: bool,
}

/// Returns Saaty's random index for a matrix of size `n`, if tabulated.
pub fn random_index(n: usize) -> Option<f64> {
    RANDOM_INDEX.get(n.wrapping_sub(1)).copied()
}

/// Computes priority weights and consistency for a pairwise matrix.
pub fn ahp_weights(pairwise: &[Vec<f64>]) -> Result<AhpResult, SpkError> {
    let size = pairwise.len();
    if size < 2 {
        return Err(SpkError::AhpTooSmall { size });
    }
    for (row_index, row) in pairwise.iter().enumerate() {
        if row.len() != size {
            return Err(SpkError::AhpNotSquare {
                rows: size,
                columns: row.len(),
            });
        }
        for (column, value) in row.iter().enumerate() {
            if !value.is_finite() || *value <= 0.0 {
                return Err(SpkError::AhpNonPositive {
                    row: row_index,
                    column,
                    value: *value,
                });
            }
        }
    }

    let n = size as f64;

    // 1. Geometric mean per row, computed in log space to stay stable.
    let mut geometric = Vec::with_capacity(size);
    for row in pairwise {
        let log_sum: f64 = row.iter().map(|value| value.ln()).sum();
        geometric.push((log_sum / n).exp());
    }
    let total: f64 = geometric.iter().sum();
    let weights: Vec<f64> = geometric.iter().map(|value| value / total).collect();

    // 2. lambda_max = average of (A w)_i / w_i.
    let mut ratio_sum = 0.0;
    for (row_index, row) in pairwise.iter().enumerate() {
        let weighted: f64 = row.iter().zip(&weights).map(|(a, w)| a * w).sum();
        ratio_sum += weighted / weights[row_index];
    }
    let lambda_max = ratio_sum / n;

    // 3. Consistency index and ratio.
    let consistency_index = if size > 1 {
        (lambda_max - n) / (n - 1.0)
    } else {
        0.0
    };
    let ri = random_index(size).unwrap_or(1.49);
    let consistency_ratio = if ri > 0.0 {
        consistency_index / ri
    } else {
        0.0
    };

    Ok(AhpResult {
        weights,
        lambda_max,
        consistency_index,
        consistency_ratio,
        is_consistent: consistency_ratio <= CONSISTENCY_THRESHOLD,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn consistent_matrix() -> Vec<Vec<f64>> {
        vec![
            vec![1.0, 3.0, 5.0],
            vec![1.0 / 3.0, 1.0, 3.0],
            vec![1.0 / 5.0, 1.0 / 3.0, 1.0],
        ]
    }

    #[test]
    fn weights_match_hand_computation() {
        let result = ahp_weights(&consistent_matrix()).unwrap();
        let expected = [0.636_985_571_7, 0.258_284_994_4, 0.104_729_433_9];
        for (actual, expected) in result.weights.iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
        }
        let sum: f64 = result.weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-12);
    }

    #[test]
    fn consistency_measures_match_hand_computation() {
        let result = ahp_weights(&consistent_matrix()).unwrap();
        assert!((result.lambda_max - 3.038_511_090_6).abs() < 1e-9);
        assert!((result.consistency_index - 0.019_255_545_3).abs() < 1e-9);
        assert!((result.consistency_ratio - 0.033_199_216_0).abs() < 1e-9);
        assert!(result.is_consistent);
    }

    #[test]
    fn inconsistent_matrix_is_flagged() {
        let matrix = vec![
            vec![1.0, 9.0, 1.0 / 9.0],
            vec![1.0 / 9.0, 1.0, 9.0],
            vec![9.0, 1.0 / 9.0, 1.0],
        ];
        let result = ahp_weights(&matrix).unwrap();
        assert!(result.consistency_ratio > 0.1);
        assert!(!result.is_consistent);
    }

    #[test]
    fn perfect_matrix_has_zero_consistency_error() {
        let matrix = vec![vec![1.0, 2.0], vec![0.5, 1.0]];
        let result = ahp_weights(&matrix).unwrap();
        assert!((result.weights[0] - 2.0 / 3.0).abs() < 1e-12);
        assert!(result.consistency_index.abs() < 1e-12);
        assert_eq!(result.consistency_ratio, 0.0);
    }

    #[test]
    fn rejects_ragged_matrix() {
        let error = ahp_weights(&[vec![1.0, 2.0], vec![1.0]]).unwrap_err();
        assert_eq!(error, SpkError::AhpNotSquare { rows: 2, columns: 1 });
    }

    #[test]
    fn rejects_too_small_matrix() {
        assert_eq!(
            ahp_weights(&[vec![1.0]]).unwrap_err(),
            SpkError::AhpTooSmall { size: 1 }
        );
    }

    #[test]
    fn rejects_non_positive_values() {
        let error = ahp_weights(&[vec![1.0, 0.0], vec![1.0, 1.0]]).unwrap_err();
        assert_eq!(
            error,
            SpkError::AhpNonPositive {
                row: 0,
                column: 1,
                value: 0.0
            }
        );
    }

    #[test]
    fn random_index_table_is_correct() {
        assert_eq!(random_index(3), Some(0.58));
        assert_eq!(random_index(4), Some(0.90));
        assert_eq!(random_index(1), Some(0.0));
        assert_eq!(random_index(0), None);
        assert_eq!(random_index(11), None);
    }
}

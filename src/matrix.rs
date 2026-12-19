//! The decision matrix: alternatives x criteria, plus its validation rules.

use crate::criteria::{validate_criteria, Criterion, CriterionKind};
use crate::csv::CsvTable;
use crate::error::SpkError;

/// A validated decision matrix.
///
/// Rows are alternatives, columns are criteria. The invariant enforced by
/// [`DecisionMatrix::validate`] is that every row has exactly one finite
/// value per criterion and that at least two criteria exist.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionMatrix {
    /// Alternative names, one per row.
    pub alternatives: Vec<String>,
    /// Criteria, one per column.
    pub criteria: Vec<Criterion>,
    values: Vec<Vec<f64>>,
}

impl DecisionMatrix {
    /// Builds a matrix from raw rows and validates it.
    ///
    /// `rows[i][j]` is the value of alternative `i` for criterion `j`.
    pub fn from_rows(
        alternatives: Vec<String>,
        criteria: Vec<Criterion>,
        rows: Vec<Vec<f64>>,
    ) -> Result<Self, SpkError> {
        let matrix = Self {
            alternatives,
            criteria,
            values: rows,
        };
        matrix.validate()?;
        Ok(matrix)
    }

    /// Parses a CSV document into a matrix.
    ///
    /// The first column of the CSV holds the alternative names, the remaining
    /// columns hold criteria values. The header row must contain one field per
    /// column (the first header field is only a label for the name column).
    /// `weights` and `kinds` must each have one entry per criterion.
    pub fn from_csv(
        input: &str,
        weights: &[f64],
        kinds: &[CriterionKind],
    ) -> Result<Self, SpkError> {
        let table = CsvTable::parse(input)?;
        if table.header.len() < 2 {
            return Err(SpkError::NotEnoughCriteria {
                found: table.header.len().saturating_sub(1),
            });
        }
        let criteria_count = table.header.len() - 1;
        if weights.len() != criteria_count {
            return Err(SpkError::WeightCountMismatch {
                criteria: criteria_count,
                weights: weights.len(),
            });
        }
        if kinds.len() != criteria_count {
            return Err(SpkError::KindCountMismatch {
                criteria: criteria_count,
                kinds: kinds.len(),
            });
        }

        let criteria: Vec<Criterion> = (0..criteria_count)
            .map(|column| {
                Criterion::new(
                    table.header[column + 1].clone(),
                    weights[column],
                    kinds[column],
                )
            })
            .collect();

        let mut alternatives = Vec::with_capacity(table.rows.len());
        let mut rows = Vec::with_capacity(table.rows.len());
        for record in &table.rows {
            if record.fields.len() != table.header.len() {
                return Err(SpkError::Csv {
                    line: record.line,
                    message: format!(
                        "expected {} columns (alternative name + {} criteria), found {}",
                        table.header.len(),
                        criteria_count,
                        record.fields.len()
                    ),
                });
            }
            let mut row = Vec::with_capacity(criteria_count);
            for (column, raw) in record.fields.iter().enumerate().skip(1) {
                let value: f64 = raw.trim().parse().map_err(|_| SpkError::Csv {
                    line: record.line,
                    message: format!(
                        "expected a number for criterion '{}', found '{}'",
                        table.header[column],
                        raw.trim()
                    ),
                })?;
                row.push(value);
            }
            alternatives.push(record.fields[0].trim().to_string());
            rows.push(row);
        }

        Self::from_rows(alternatives, criteria, rows)
    }

    /// Read-only access to the raw values.
    pub fn values(&self) -> &[Vec<f64>] {
        &self.values
    }

    /// One alternative row, if the index is in range.
    pub fn row(&self, index: usize) -> Option<&[f64]> {
        self.values.get(index).map(|row| row.as_slice())
    }

    /// Number of alternatives (rows).
    pub fn alternative_count(&self) -> usize {
        self.values.len()
    }

    /// Number of criteria (columns).
    pub fn criterion_count(&self) -> usize {
        self.criteria.len()
    }

    /// Checks every structural and numeric invariant of the matrix.
    pub fn validate(&self) -> Result<(), SpkError> {
        if self.values.is_empty() || self.alternatives.is_empty() {
            return Err(SpkError::NoAlternatives);
        }
        if self.criteria.len() < 2 {
            return Err(SpkError::NotEnoughCriteria {
                found: self.criteria.len(),
            });
        }
        validate_criteria(&self.criteria)?;
        if self.alternatives.len() != self.values.len() {
            return Err(SpkError::DimensionMismatch {
                expected: self.alternatives.len(),
                found: self.values.len(),
            });
        }
        for (row_index, row) in self.values.iter().enumerate() {
            if row.len() != self.criteria.len() {
                return Err(SpkError::DimensionMismatch {
                    expected: self.criteria.len(),
                    found: row.len(),
                });
            }
            for (column, value) in row.iter().enumerate() {
                if !value.is_finite() {
                    return Err(SpkError::NonFiniteValue {
                        row: row_index,
                        column,
                        value: *value,
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_by_two(values: Vec<Vec<f64>>) -> Result<DecisionMatrix, SpkError> {
        DecisionMatrix::from_rows(
            vec!["A1".to_string(), "A2".to_string()],
            vec![Criterion::benefit("c1", 0.5), Criterion::cost("c2", 0.5)],
            values,
        )
    }

    #[test]
    fn accepts_a_well_formed_matrix() {
        let matrix = two_by_two(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
        assert_eq!(matrix.alternative_count(), 2);
        assert_eq!(matrix.criterion_count(), 2);
        assert_eq!(matrix.row(1), Some(&[3.0, 4.0][..]));
        assert_eq!(matrix.row(9), None);
    }

    #[test]
    fn rejects_empty_matrix() {
        let error = two_by_two(vec![]).unwrap_err();
        assert_eq!(error, SpkError::NoAlternatives);
    }

    #[test]
    fn rejects_single_criterion() {
        let error = DecisionMatrix::from_rows(
            vec!["A1".to_string()],
            vec![Criterion::benefit("only", 1.0)],
            vec![vec![1.0]],
        )
        .unwrap_err();
        assert_eq!(error, SpkError::NotEnoughCriteria { found: 1 });
    }

    #[test]
    fn rejects_row_of_wrong_width() {
        let error = two_by_two(vec![vec![1.0, 2.0], vec![3.0]]).unwrap_err();
        assert_eq!(
            error,
            SpkError::DimensionMismatch {
                expected: 2,
                found: 1
            }
        );
    }

    #[test]
    fn rejects_non_finite_values() {
        let error = two_by_two(vec![vec![1.0, f64::INFINITY], vec![3.0, 4.0]]).unwrap_err();
        assert_eq!(
            error,
            SpkError::NonFiniteValue {
                row: 0,
                column: 1,
                value: f64::INFINITY
            }
        );
    }

    #[test]
    fn rejects_missing_alternative_name_row() {
        let error = DecisionMatrix::from_rows(
            vec!["A1".to_string()],
            vec![Criterion::benefit("c1", 1.0), Criterion::benefit("c2", 1.0)],
            vec![vec![1.0, 1.0], vec![2.0, 2.0]],
        )
        .unwrap_err();
        assert_eq!(
            error,
            SpkError::DimensionMismatch {
                expected: 1,
                found: 2
            }
        );
    }

    #[test]
    fn builds_from_csv() {
        let csv = "alternative,price,quality\nLaptop A,10,8\nLaptop B,8,6\n";
        let matrix = DecisionMatrix::from_csv(
            csv,
            &[0.5, 0.5],
            &[CriterionKind::Cost, CriterionKind::Benefit],
        )
        .unwrap();
        assert_eq!(matrix.alternatives, vec!["Laptop A", "Laptop B"]);
        assert_eq!(matrix.values(), &[vec![10.0, 8.0], vec![8.0, 6.0]]);
        assert_eq!(matrix.criteria[0].kind, CriterionKind::Cost);
    }

    #[test]
    fn csv_rejects_weight_count_mismatch() {
        let csv = "alternative,a,b\nA1,1,2\n";
        let error = DecisionMatrix::from_csv(csv, &[1.0], &[CriterionKind::Benefit; 2]).unwrap_err();
        assert_eq!(
            error,
            SpkError::WeightCountMismatch {
                criteria: 2,
                weights: 1
            }
        );
    }

    #[test]
    fn csv_rejects_kind_count_mismatch() {
        let csv = "alternative,a,b\nA1,1,2\n";
        let error = DecisionMatrix::from_csv(csv, &[1.0, 1.0], &[CriterionKind::Benefit]).unwrap_err();
        assert_eq!(
            error,
            SpkError::KindCountMismatch {
                criteria: 2,
                kinds: 1
            }
        );
    }

    #[test]
    fn csv_rejects_non_numeric_cell() {
        let csv = "alternative,a,b\nA1,1,oops\n";
        let error = DecisionMatrix::from_csv(csv, &[1.0, 1.0], &[CriterionKind::Benefit; 2]).unwrap_err();
        assert!(matches!(error, SpkError::Csv { line: 2, .. }));
    }
}

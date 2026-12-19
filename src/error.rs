//! Error types shared by the whole crate.
//!
//! `spk-core` deliberately avoids third-party error crates: [`SpkError`]
//! implements [`std::error::Error`] and [`std::fmt::Display`] by hand.

use std::fmt;

/// Every failure mode of the library and the CLI.
///
/// The enum is exhaustive and non-exhaustive-free on purpose: callers can
/// match on it without a wildcard arm.
#[derive(Debug, Clone, PartialEq)]
pub enum SpkError {
    /// The decision matrix has no alternative rows.
    NoAlternatives,
    /// The criteria list is empty.
    EmptyCriteria,
    /// Fewer than two criteria were provided.
    NotEnoughCriteria {
        /// Number of criteria that were actually provided.
        found: usize,
    },
    /// A criterion name is empty or whitespace only.
    CriterionNameEmpty {
        /// Zero-based position of the offending criterion.
        index: usize,
    },
    /// A criterion weight is not finite or not strictly positive.
    InvalidWeight {
        /// Zero-based position of the offending criterion.
        index: usize,
        /// The rejected weight.
        weight: f64,
    },
    /// A matrix cell is NaN or infinite.
    NonFiniteValue {
        /// Zero-based alternative row.
        row: usize,
        /// Zero-based criterion column.
        column: usize,
        /// The rejected value.
        value: f64,
    },
    /// A row or matrix does not have the expected width.
    DimensionMismatch {
        /// Expected number of columns.
        expected: usize,
        /// Number of columns that were found.
        found: usize,
    },
    /// The number of weights does not match the number of criteria.
    WeightCountMismatch {
        /// Number of criteria.
        criteria: usize,
        /// Number of weights supplied.
        weights: usize,
    },
    /// The number of benefit/cost flags does not match the number of criteria.
    KindCountMismatch {
        /// Number of criteria.
        criteria: usize,
        /// Number of flags supplied.
        kinds: usize,
    },
    /// A CSV document could not be parsed.
    Csv {
        /// One-based line number where the problem was detected.
        line: usize,
        /// Human readable explanation.
        message: String,
    },
    /// The CSV document contains no records at all.
    CsvEmpty,
    /// The AHP pairwise matrix is not square.
    AhpNotSquare {
        /// Number of rows.
        rows: usize,
        /// Number of columns of the offending row.
        columns: usize,
    },
    /// The AHP pairwise matrix is smaller than 2x2.
    AhpTooSmall {
        /// Matrix size.
        size: usize,
    },
    /// An AHP pairwise value is zero, negative, NaN or infinite.
    AhpNonPositive {
        /// Zero-based row.
        row: usize,
        /// Zero-based column.
        column: usize,
        /// The rejected value.
        value: f64,
    },
    /// Reading or writing a file failed.
    Io {
        /// Path that was accessed.
        path: String,
        /// Underlying operating-system message.
        message: String,
    },
    /// A command line argument is missing or malformed.
    InvalidArgument {
        /// Flag or command that was rejected.
        name: String,
        /// Explanation or offending value.
        value: String,
    },
}

impl fmt::Display for SpkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpkError::NoAlternatives => {
                write!(f, "decision matrix must contain at least one alternative")
            }
            SpkError::EmptyCriteria => write!(f, "at least one criterion is required"),
            SpkError::NotEnoughCriteria { found } => write!(
                f,
                "at least 2 criteria are required for a multi-criteria ranking, found {found}"
            ),
            SpkError::CriterionNameEmpty { index } => {
                write!(f, "criterion #{} has an empty name", index + 1)
            }
            SpkError::InvalidWeight { index, weight } => write!(
                f,
                "criterion #{} has an invalid weight ({weight}); weights must be finite and greater than zero",
                index + 1
            ),
            SpkError::NonFiniteValue {
                row,
                column,
                value,
            } => write!(
                f,
                "matrix value at alternative {} and criterion {} is not finite ({value})",
                row + 1,
                column + 1
            ),
            SpkError::DimensionMismatch { expected, found } => {
                write!(f, "dimension mismatch: expected {expected}, found {found}")
            }
            SpkError::WeightCountMismatch { criteria, weights } => write!(
                f,
                "expected {criteria} weights (one per criterion), got {weights}"
            ),
            SpkError::KindCountMismatch { criteria, kinds } => write!(
                f,
                "expected {criteria} benefit/cost flags (one per criterion), got {kinds}"
            ),
            SpkError::Csv { line, message } => write!(f, "CSV error on line {line}: {message}"),
            SpkError::CsvEmpty => write!(f, "CSV input is empty"),
            SpkError::AhpNotSquare { rows, columns } => write!(
                f,
                "AHP pairwise matrix must be square, got {rows} rows and {columns} columns"
            ),
            SpkError::AhpTooSmall { size } => write!(
                f,
                "AHP pairwise matrix must be at least 2x2, got {size}x{size}"
            ),
            SpkError::AhpNonPositive { row, column, value } => write!(
                f,
                "AHP pairwise value at row {}, column {} must be positive and finite ({value})",
                row + 1,
                column + 1
            ),
            SpkError::Io { path, message } => write!(f, "I/O error for {path}: {message}"),
            SpkError::InvalidArgument { name, value } => {
                write!(f, "invalid argument {name}: {value}")
            }
        }
    }
}

impl std::error::Error for SpkError {}

#[cfg(test)]
mod tests {
    use super::SpkError;

    #[test]
    fn display_is_human_readable() {
        let error = SpkError::InvalidWeight {
            index: 0,
            weight: -1.0,
        };
        assert_eq!(
            error.to_string(),
            "criterion #1 has an invalid weight (-1); weights must be finite and greater than zero"
        );
    }

    #[test]
    fn implements_std_error() {
        let error: Box<dyn std::error::Error> = Box::new(SpkError::CsvEmpty);
        assert_eq!(error.to_string(), "CSV input is empty");
    }
}

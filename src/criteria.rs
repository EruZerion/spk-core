//! Criteria definitions: a name, a weight and a benefit/cost direction.

use std::fmt;

use crate::error::SpkError;

/// Direction of a criterion.
///
/// * [`CriterionKind::Benefit`] - larger is better (e.g. quality, profit).
/// * [`CriterionKind::Cost`] - smaller is better (e.g. price, distance).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CriterionKind {
    /// Larger values are preferred.
    Benefit,
    /// Smaller values are preferred.
    Cost,
}

impl CriterionKind {
    /// Maps a CLI style flag (`true` = benefit, `false` = cost) to a kind.
    pub fn from_flag(benefit: bool) -> Self {
        if benefit {
            CriterionKind::Benefit
        } else {
            CriterionKind::Cost
        }
    }

    /// Returns `true` for [`CriterionKind::Benefit`].
    pub fn is_benefit(self) -> bool {
        matches!(self, CriterionKind::Benefit)
    }
}

impl fmt::Display for CriterionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CriterionKind::Benefit => write!(f, "benefit"),
            CriterionKind::Cost => write!(f, "cost"),
        }
    }
}

/// A single decision criterion.
#[derive(Debug, Clone, PartialEq)]
pub struct Criterion {
    /// Human readable name, also used as the CSV column header.
    pub name: String,
    /// Relative importance. Must be finite and strictly positive.
    pub weight: f64,
    /// Whether larger values are better or worse.
    pub kind: CriterionKind,
}

impl Criterion {
    /// Creates a criterion.
    pub fn new(name: impl Into<String>, weight: f64, kind: CriterionKind) -> Self {
        Self {
            name: name.into(),
            weight,
            kind,
        }
    }

    /// Creates a benefit criterion (larger is better).
    pub fn benefit(name: impl Into<String>, weight: f64) -> Self {
        Self::new(name, weight, CriterionKind::Benefit)
    }

    /// Creates a cost criterion (smaller is better).
    pub fn cost(name: impl Into<String>, weight: f64) -> Self {
        Self::new(name, weight, CriterionKind::Cost)
    }
}

/// Validates a criteria list: non-empty, named, finite and positive weights.
///
/// Weights are *not* required to sum to one; every method normalises them
/// implicitly because they are only ever used as relative factors.
pub fn validate_criteria(criteria: &[Criterion]) -> Result<(), SpkError> {
    if criteria.is_empty() {
        return Err(SpkError::EmptyCriteria);
    }
    for (index, criterion) in criteria.iter().enumerate() {
        if criterion.name.trim().is_empty() {
            return Err(SpkError::CriterionNameEmpty { index });
        }
        if !criterion.weight.is_finite() || criterion.weight <= 0.0 {
            return Err(SpkError::InvalidWeight {
                index,
                weight: criterion.weight,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_criteria() {
        let criteria = vec![Criterion::benefit("quality", 0.6), Criterion::cost("price", 0.4)];
        assert!(validate_criteria(&criteria).is_ok());
    }

    #[test]
    fn rejects_empty_list() {
        assert_eq!(validate_criteria(&[]), Err(SpkError::EmptyCriteria));
    }

    #[test]
    fn rejects_non_positive_weight() {
        let criteria = vec![Criterion::benefit("quality", 0.0)];
        assert_eq!(
            validate_criteria(&criteria),
            Err(SpkError::InvalidWeight {
                index: 0,
                weight: 0.0
            })
        );
    }

    #[test]
    fn rejects_non_finite_weight() {
        let criteria = vec![Criterion::benefit("quality", f64::NAN)];
        assert!(matches!(
            validate_criteria(&criteria),
            Err(SpkError::InvalidWeight { index: 0, .. })
        ));
    }

    #[test]
    fn rejects_blank_name() {
        let criteria = vec![Criterion::benefit("   ", 1.0)];
        assert_eq!(
            validate_criteria(&criteria),
            Err(SpkError::CriterionNameEmpty { index: 0 })
        );
    }

    #[test]
    fn kind_flags_round_trip() {
        assert!(CriterionKind::from_flag(true).is_benefit());
        assert!(!CriterionKind::from_flag(false).is_benefit());
        assert_eq!(CriterionKind::Cost.to_string(), "cost");
    }
}

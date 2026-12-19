//! Ranking of scored alternatives.

use std::fmt;

/// One alternative with its score.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    /// Alternative name.
    pub alternative: String,
    /// Score produced by the method (higher is better).
    pub score: f64,
}

impl fmt::Display for Ranked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({:.6})", self.alternative, self.score)
    }
}

/// Sorts `(alternative, score)` pairs by score, descending.
///
/// Ties are broken by alternative name (ascending) so that the output is
/// deterministic for a given input, regardless of the original row order.
pub fn rank<I>(entries: I) -> Vec<Ranked>
where
    I: IntoIterator<Item = (String, f64)>,
{
    let mut ranked: Vec<Ranked> = entries
        .into_iter()
        .map(|(alternative, score)| Ranked { alternative, score })
        .collect();
    ranked.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.alternative.cmp(&right.alternative))
    });
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_descending() {
        let ranked = rank(vec![
            ("A".to_string(), 0.2),
            ("B".to_string(), 0.9),
            ("C".to_string(), 0.5),
        ]);
        let names: Vec<&str> = ranked.iter().map(|item| item.alternative.as_str()).collect();
        assert_eq!(names, vec!["B", "C", "A"]);
    }

    #[test]
    fn breaks_ties_by_name() {
        let ranked = rank(vec![
            ("zeta".to_string(), 0.5),
            ("alpha".to_string(), 0.5),
            ("mid".to_string(), 0.5),
        ]);
        let names: Vec<&str> = ranked.iter().map(|item| item.alternative.as_str()).collect();
        assert_eq!(names, vec!["alpha", "mid", "zeta"]);
    }

    #[test]
    fn handles_empty_input() {
        assert!(rank(Vec::<(String, f64)>::new()).is_empty());
    }

    #[test]
    fn display_formats_score() {
        let item = Ranked {
            alternative: "Laptop A".to_string(),
            score: 0.5,
        };
        assert_eq!(item.to_string(), "Laptop A (0.500000)");
    }
}

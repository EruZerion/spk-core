//! # spk-core
//!
//! A zero-dependency Rust library and CLI for **Sistem Pendukung Keputusan**
//! (decision support systems) built on multi-criteria decision making
//! (MCDM) methods: **TOPSIS**, **SAW** and **AHP**.
//!
//! The crate is `std`-only and works offline: no external crates, no build
//! scripts, no network access.
//!
//! ## Quick start
//!
//! ```
//! use spk_core::{DecisionMatrix, Criterion, CriterionKind, topsis};
//!
//! let matrix = DecisionMatrix::from_rows(
//!     vec!["Laptop A".to_string(), "Laptop B".to_string()],
//!     vec![
//!         Criterion::new("price", 0.4, CriterionKind::Cost),
//!         Criterion::new("quality", 0.6, CriterionKind::Benefit),
//!     ],
//!     vec![vec![12_000_000.0, 8.0], vec![9_500_000.0, 7.0]],
//! )
//! .expect("valid matrix");
//!
//! let result = topsis(&matrix).expect("topsis runs");
//! assert_eq!(result.ranking.len(), 2);
//! assert!((0.0..=1.0).contains(&result.ranking[0].score));
//! ```
//!
//! ## Modules
//!
//! * [`criteria`] - [`Criterion`] and [`CriterionKind`].
//! * [`matrix`] - [`DecisionMatrix`] and its validation rules.
//! * [`csv`] - a small correct CSV parser.
//! * [`methods`] - [`topsis`], [`saw`] and [`ahp_weights`].
//! * [`ranking`] - [`Ranked`] and the deterministic sort.
//! * [`report`] - Markdown report rendering.
//! * [`error`] - [`SpkError`].

pub mod criteria;
pub mod csv;
pub mod error;
pub mod matrix;
pub mod methods;
pub mod ranking;
pub mod report;

pub use criteria::{validate_criteria, Criterion, CriterionKind};
pub use csv::{parse_numeric_matrix, parse_records, CsvRecord, CsvTable, NumericMatrix};
pub use error::SpkError;
pub use matrix::DecisionMatrix;
pub use methods::ahp::{ahp_weights, random_index, AhpResult, CONSISTENCY_THRESHOLD, RANDOM_INDEX};
pub use methods::saw::{saw, SawResult};
pub use methods::topsis::{topsis, TopsisResult};
pub use ranking::{rank, Ranked};
pub use report::Report;

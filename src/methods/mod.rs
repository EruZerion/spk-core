//! Multi-criteria decision methods.
//!
//! * [`topsis`] - Technique for Order Preference by Similarity to Ideal Solution.
//! * [`saw`] - Simple Additive Weighting.
//! * [`ahp`] - Analytic Hierarchy Process (priority weights + consistency).

pub mod ahp;
pub mod saw;
pub mod topsis;

pub use ahp::{ahp_weights, AhpResult};
pub use saw::{saw, SawResult};
pub use topsis::{topsis, TopsisResult};

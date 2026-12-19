//! End-to-end tests for spk-core.
//!
//! Every expected number below was computed by hand (or with an independent
//! calculator) from the formulas documented in `docs/method.md`; the comment
//! above each test shows the arithmetic so a reader can reproduce it.

use spk_core::criteria::CriterionKind;
use spk_core::csv::{parse_numeric_matrix, parse_records, CsvTable};
use spk_core::error::SpkError;
use spk_core::matrix::DecisionMatrix;
use spk_core::methods::ahp::ahp_weights;
use spk_core::methods::saw::saw;
use spk_core::methods::topsis::topsis;
use spk_core::report::Report;
use spk_core::{Criterion, SpkError as RootError};

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

/// Shared 3x2 example, both criteria are benefits, weights 0.6 and 0.4.
///
/// ```text
///        c1   c2
/// A1      4    2
/// A2      3    5
/// A3      2    3
/// ```
fn example_matrix() -> DecisionMatrix {
    DecisionMatrix::from_rows(
        vec!["A1".to_string(), "A2".to_string(), "A3".to_string()],
        vec![
            Criterion::new("c1", 0.6, CriterionKind::Benefit),
            Criterion::new("c2", 0.4, CriterionKind::Benefit),
        ],
        vec![vec![4.0, 2.0], vec![3.0, 5.0], vec![2.0, 3.0]],
    )
    .expect("example matrix is valid")
}

// ---------------------------------------------------------------------------
// TOPSIS
// ---------------------------------------------------------------------------

/// Vector normalisation denominators:
/// c1 = sqrt(4^2 + 3^2 + 2^2) = sqrt(29) = 5.385164807
/// c2 = sqrt(2^2 + 5^2 + 3^2) = sqrt(38) = 6.164414003
///
/// Weighted matrix (w = 0.6, 0.4):
/// A1 = (0.445669, 0.129777)
/// A2 = (0.334252, 0.324443)
/// A3 = (0.222835, 0.194666)
///
/// Ideal positive A+ = (0.445669, 0.324443), ideal negative A- = (0.222835, 0.129777).
///
/// D+:  A1 = sqrt(0^2 + 0.194666^2) = 0.194665705
///      A2 = sqrt(0.111417^2 + 0^2) = 0.111417203
///      A3 = sqrt(0.222835^2 + 0.129777^2) = 0.257870661
/// D-:  A1 = sqrt(0.222835^2 + 0^2) = 0.222834406
///      A2 = sqrt(0.111417^2 + 0.194666^2) = 0.224295631
///      A3 = sqrt(0^2 + 0.064889^2) = 0.064888568
///
/// Ci = D- / (D+ + D-):
/// A1 = 0.222834406 / 0.417500111 = 0.533734962
/// A2 = 0.224295631 / 0.335712834 = 0.668117535
/// A3 = 0.064888568 / 0.322759229 = 0.201043263
#[test]
fn topsis_matches_hand_computed_closeness() {
    let result = topsis(&example_matrix()).expect("topsis runs");

    let expected_d_plus = [0.194665705, 0.111417203, 0.257870661];
    let expected_d_minus = [0.222834406, 0.224295631, 0.064888568];
    let expected_ci = [0.533734962, 0.668117535, 0.201043263];

    for index in 0..3 {
        assert!(
            close(result.separation_positive[index], expected_d_plus[index], 1e-6),
            "D+[{index}] = {} != {}",
            result.separation_positive[index],
            expected_d_plus[index]
        );
        assert!(
            close(result.separation_negative[index], expected_d_minus[index], 1e-6),
            "D-[{index}] = {} != {}",
            result.separation_negative[index],
            expected_d_minus[index]
        );
        assert!(
            close(result.closeness[index], expected_ci[index], 1e-6),
            "Ci[{index}] = {} != {}",
            result.closeness[index],
            expected_ci[index]
        );
    }

    // Ranking is Ci descending: A2 > A1 > A3.
    let order: Vec<&str> = result.ranking.iter().map(|item| item.alternative.as_str()).collect();
    assert_eq!(order, vec!["A2", "A1", "A3"]);
}

#[test]
fn topsis_treats_cost_criteria_as_worse_when_larger() {
    // price is a cost: the cheapest alternative must win when quality is equal.
    let matrix = DecisionMatrix::from_rows(
        vec!["cheap".to_string(), "expensive".to_string()],
        vec![
            Criterion::new("price", 0.5, CriterionKind::Cost),
            Criterion::new("quality", 0.5, CriterionKind::Benefit),
        ],
        vec![vec![10.0, 8.0], vec![40.0, 8.0]],
    )
    .unwrap();
    let result = topsis(&matrix).unwrap();
    assert_eq!(result.ranking[0].alternative, "cheap");
}

#[test]
fn topsis_rejects_invalid_matrix() {
    let matrix = DecisionMatrix::from_rows(
        vec!["A1".to_string(), "A2".to_string()],
        vec![Criterion::benefit("c1", 1.0), Criterion::benefit("c2", 1.0)],
        vec![vec![1.0, 2.0], vec![3.0, f64::NAN]],
    );
    // NaN never compares equal to itself, so match on the variant instead.
    assert!(matches!(
        matrix.unwrap_err(),
        SpkError::NonFiniteValue {
            row: 1,
            column: 1,
            ..
        }
    ));
}

// ---------------------------------------------------------------------------
// SAW
// ---------------------------------------------------------------------------

/// Column maxima: c1 = 4, c2 = 5. Normalised (benefit, x / max):
/// A1 = (1.00, 0.40) -> S = 0.6*1.00 + 0.4*0.40 = 0.76
/// A2 = (0.75, 1.00) -> S = 0.6*0.75 + 0.4*1.00 = 0.85
/// A3 = (0.50, 0.60) -> S = 0.6*0.50 + 0.4*0.60 = 0.54
#[test]
fn saw_matches_hand_computed_scores() {
    let result = saw(&example_matrix()).expect("saw runs");
    assert!(close(result.scores[0], 0.76, 1e-12));
    assert!(close(result.scores[1], 0.85, 1e-12));
    assert!(close(result.scores[2], 0.54, 1e-12));
    let order: Vec<&str> = result.ranking.iter().map(|item| item.alternative.as_str()).collect();
    assert_eq!(order, vec!["A2", "A1", "A3"]);
}

/// Cost normalisation uses min / x:
/// price column (10, 20) -> min = 10 -> A1 = 1.0, A2 = 0.5
/// quality column (5, 5) -> max = 5 -> both 1.0
/// With equal weights: A1 = 1.0, A2 = 0.75.
#[test]
fn saw_cost_criterion_matches_hand_computation() {
    let matrix = DecisionMatrix::from_rows(
        vec!["A1".to_string(), "A2".to_string()],
        vec![
            Criterion::new("price", 0.5, CriterionKind::Cost),
            Criterion::new("quality", 0.5, CriterionKind::Benefit),
        ],
        vec![vec![10.0, 5.0], vec![20.0, 5.0]],
    )
    .unwrap();
    let result = saw(&matrix).unwrap();
    assert!(close(result.scores[0], 1.0, 1e-12));
    assert!(close(result.scores[1], 0.75, 1e-12));
}

// ---------------------------------------------------------------------------
// AHP
// ---------------------------------------------------------------------------

/// Pairwise matrix (Saaty):
/// ```text
///         A      B      C
/// A       1      3      5
/// B     1/3      1      3
/// C     1/5    1/3      1
/// ```
/// Geometric means: gA = (1*3*5)^(1/3) = 15^(1/3) = 2.466212
///                   gB = (1*3*(1/3))^(1/3) = 1.0  -- wait: (1/3)*1*3 = 1 -> 1.0
///                   gC = ((1/5)*(1/3)*1)^(1/3) = (0.066667)^(1/3) = 0.405480
/// Sum = 3.871692 -> w = (0.636986, 0.258285, 0.104729).
/// Aw = (1.969206, 0.797319, 0.321664) -> lambda_max = mean(Aw/w) = 3.038511
/// CI = (3.038511 - 3) / 2 = 0.019256 ; RI(3) = 0.58 -> CR = 0.033199 <= 0.1
#[test]
fn ahp_matches_hand_computed_weights_and_consistency() {
    let pairwise = vec![
        vec![1.0, 3.0, 5.0],
        vec![1.0 / 3.0, 1.0, 3.0],
        vec![1.0 / 5.0, 1.0 / 3.0, 1.0],
    ];
    let result = ahp_weights(&pairwise).expect("ahp runs");

    let expected_weights = [0.6369855717, 0.2582849944, 0.1047294339];
    for (actual, expected) in result.weights.iter().zip(expected_weights) {
        assert!(close(*actual, expected, 1e-9), "{actual} != {expected}");
    }
    assert!(close(result.lambda_max, 3.0385110906, 1e-9));
    assert!(close(result.consistency_index, 0.0192555453, 1e-9));
    assert!(close(result.consistency_ratio, 0.0331992160, 1e-9));
    assert!(result.is_consistent);

    let sum: f64 = result.weights.iter().sum();
    assert!(close(sum, 1.0, 1e-12));
}

#[test]
fn ahp_flags_inconsistent_judgements() {
    // Deliberately cyclic preferences: A>B, B>C, C>A with equal strength.
    let pairwise = vec![
        vec![1.0, 9.0, 1.0 / 9.0],
        vec![1.0 / 9.0, 1.0, 9.0],
        vec![9.0, 1.0 / 9.0, 1.0],
    ];
    let result = ahp_weights(&pairwise).unwrap();
    assert!(result.consistency_ratio > 0.1);
    assert!(!result.is_consistent);
}

#[test]
fn ahp_rejects_malformed_matrices() {
    assert_eq!(
        ahp_weights(&[vec![1.0, 2.0, 3.0], vec![1.0, 1.0, 1.0]]).unwrap_err(),
        SpkError::AhpNotSquare {
            rows: 2,
            columns: 3
        }
    );
    assert_eq!(
        ahp_weights(&[vec![1.0]]).unwrap_err(),
        SpkError::AhpTooSmall { size: 1 }
    );
    assert!(matches!(
        ahp_weights(&[vec![1.0, -2.0], vec![1.0, 1.0]]).unwrap_err(),
        SpkError::AhpNonPositive { row: 0, column: 1, .. }
    ));
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

#[test]
fn csv_handles_quoting_comments_and_crlf() {
    let input = "# a comment\r\n\
                 name,value\r\n\
                 \"Laptop, Pro\",10\r\n\
                 \"He said \"\"hi\"\"\",20\r\n\
                 \r\n\
                 plain,30\r\n";
    let records = parse_records(input).expect("csv parses");
    let fields: Vec<Vec<String>> = records.into_iter().map(|record| record.fields).collect();
    assert_eq!(
        fields,
        vec![
            vec!["name".to_string(), "value".to_string()],
            vec!["Laptop, Pro".to_string(), "10".to_string()],
            vec!["He said \"hi\"".to_string(), "20".to_string()],
            vec!["plain".to_string(), "30".to_string()],
        ]
    );
}

#[test]
fn csv_keeps_newlines_inside_quoted_fields() {
    let records = parse_records("\"two\nlines\",1\n").unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].fields[0], "two\nlines");
}

#[test]
fn csv_reports_unterminated_quote() {
    let error = parse_records("a,\"b\n").unwrap_err();
    assert!(matches!(error, SpkError::Csv { line: 1, .. }));
}

#[test]
fn csv_table_splits_header() {
    let table = CsvTable::parse("alt,a,b\nA1,1,2\n").unwrap();
    assert_eq!(table.header, vec!["alt", "a", "b"]);
    assert_eq!(table.rows.len(), 1);
}

#[test]
fn numeric_matrix_reads_labelled_pairwise_input() {
    let numeric = parse_numeric_matrix(",A,B\nA,1,2\nB,0.5,1\n").unwrap();
    assert_eq!(numeric.labels, vec!["A", "B"]);
    assert_eq!(numeric.values, vec![vec![1.0, 2.0], vec![0.5, 1.0]]);
}

// ---------------------------------------------------------------------------
// Validation, ranking and reports
// ---------------------------------------------------------------------------

#[test]
fn matrix_validation_errors_are_specific() {
    let not_enough = DecisionMatrix::from_rows(
        vec!["A1".to_string()],
        vec![Criterion::benefit("only", 1.0)],
        vec![vec![1.0]],
    )
    .unwrap_err();
    assert_eq!(not_enough, SpkError::NotEnoughCriteria { found: 1 });

    let bad_weight = DecisionMatrix::from_rows(
        vec!["A1".to_string()],
        vec![Criterion::benefit("a", 1.0), Criterion::benefit("b", -1.0)],
        vec![vec![1.0, 2.0]],
    )
    .unwrap_err();
    assert_eq!(
        bad_weight,
        SpkError::InvalidWeight {
            index: 1,
            weight: -1.0
        }
    );

    let no_rows = DecisionMatrix::from_rows(
        vec![],
        vec![Criterion::benefit("a", 1.0), Criterion::benefit("b", 1.0)],
        vec![],
    )
    .unwrap_err();
    assert_eq!(no_rows, SpkError::NoAlternatives);
}

#[test]
fn ranking_breaks_ties_by_name() {
    let ranked = spk_core::rank(vec![
        ("beta".to_string(), 0.5),
        ("alpha".to_string(), 0.5),
        ("gamma".to_string(), 0.9),
    ]);
    let names: Vec<&str> = ranked.iter().map(|item| item.alternative.as_str()).collect();
    assert_eq!(names, vec!["gamma", "alpha", "beta"]);
}

#[test]
fn report_contains_method_criteria_ranking_and_values() {
    let matrix = example_matrix();
    let result = topsis(&matrix).unwrap();
    let markdown = Report::for_topsis(&matrix, &result).to_markdown();
    assert!(markdown.contains("**Method:** TOPSIS"));
    assert!(markdown.contains("## Criteria"));
    assert!(markdown.contains("| 1 | c1 | 0.6000 | benefit |"));
    assert!(markdown.contains("## Ranking"));
    assert!(markdown.contains("| 1 | A2 |"));
    assert!(markdown.contains("## Computed values"));
    assert!(markdown.contains("Ci (A1)"));
}

#[test]
fn error_type_is_reachable_from_the_crate_root() {
    let error: RootError = SpkError::CsvEmpty;
    assert_eq!(error.to_string(), "CSV input is empty");
}

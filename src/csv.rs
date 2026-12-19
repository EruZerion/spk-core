//! A small, correct CSV parser written with the standard library only.
//!
//! Supported syntax:
//!
//! * comma separated fields,
//! * quoted fields (`"..."`) that may contain commas, escaped quotes (`""`)
//!   and line breaks,
//! * `LF` and `CRLF` line endings,
//! * comment lines whose first field starts with `#`,
//! * blank lines are ignored.

use crate::error::SpkError;

/// One logical CSV record together with the line it started on.
#[derive(Debug, Clone, PartialEq)]
pub struct CsvRecord {
    /// One-based line number where the record starts.
    pub line: usize,
    /// Fields of the record, in order.
    pub fields: Vec<String>,
}

/// A CSV document with a header row and data records.
#[derive(Debug, Clone, PartialEq)]
pub struct CsvTable {
    /// First record of the document, trimmed.
    pub header: Vec<String>,
    /// Remaining records.
    pub rows: Vec<CsvRecord>,
}

impl CsvTable {
    /// Splits a CSV document into a header and data rows.
    pub fn parse(input: &str) -> Result<Self, SpkError> {
        let mut records = parse_records(input)?;
        if records.is_empty() {
            return Err(SpkError::CsvEmpty);
        }
        let header = records
            .remove(0)
            .fields
            .into_iter()
            .map(|field| field.trim().to_string())
            .collect();
        Ok(Self {
            header,
            rows: records,
        })
    }

    /// Number of data rows (header excluded).
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Returns `true` when the document has no data rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// A numeric matrix read from CSV, used by AHP.
#[derive(Debug, Clone, PartialEq)]
pub struct NumericMatrix {
    /// Column names (from the header, or `C1..Cn` when there is no header).
    pub labels: Vec<String>,
    /// Numeric values, row by row.
    pub values: Vec<Vec<f64>>,
    /// One-based lines the rows came from.
    pub lines: Vec<usize>,
}

/// Parses a CSV document into records.
///
/// Comment lines and blank lines are dropped. An unterminated quoted field is
/// reported as [`SpkError::Csv`].
pub fn parse_records(input: &str) -> Result<Vec<CsvRecord>, SpkError> {
    let mut records: Vec<CsvRecord> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut line = 1usize;
    let mut record_line = 1usize;
    let mut chars = input.chars().peekable();

    while let Some(character) = chars.next() {
        if in_quotes {
            match character {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                '\n' => {
                    line += 1;
                    field.push('\n');
                }
                '\r' => {
                    // Normalise CRLF inside quoted fields to a single LF.
                    if chars.peek() != Some(&'\n') {
                        field.push('\r');
                    }
                }
                other => field.push(other),
            }
        } else {
            match character {
                '"' => in_quotes = true,
                ',' => record.push(std::mem::take(&mut field)),
                '\n' => {
                    record.push(std::mem::take(&mut field));
                    push_record(&mut records, &mut record, record_line);
                    line += 1;
                    record_line = line;
                }
                '\r' => {} // CRLF: the LF terminates the record
                other => field.push(other),
            }
        }
    }

    if in_quotes {
        return Err(SpkError::Csv {
            line: record_line,
            message: "unterminated quoted field".to_string(),
        });
    }

    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        push_record(&mut records, &mut record, record_line);
    }

    Ok(records)
}

fn push_record(records: &mut Vec<CsvRecord>, record: &mut Vec<String>, line: usize) {
    let is_blank = record.len() == 1 && record[0].trim().is_empty();
    let is_comment = record
        .first()
        .map(|field| field.trim_start().starts_with('#'))
        .unwrap_or(false);
    if is_blank || is_comment {
        record.clear();
        return;
    }
    records.push(CsvRecord {
        line,
        fields: std::mem::take(record),
    });
}

/// Parses a square-ish numeric matrix such as an AHP pairwise comparison.
///
/// The first record is treated as a header when it contains a non-numeric
/// field. A leading row label (a non-numeric first field) is dropped from both
/// the header and the data rows, so both of the following are equivalent:
///
/// ```text
/// ,A,B,C
/// A,1,3,5
/// B,1/3,1,3
/// ```
///
/// (the header row is optional; `1/3` must be written as a decimal such as
/// `0.3333`).
pub fn parse_numeric_matrix(input: &str) -> Result<NumericMatrix, SpkError> {
    let records = parse_records(input)?;
    if records.is_empty() {
        return Err(SpkError::CsvEmpty);
    }

    let mut records = records.into_iter().peekable();
    let first_is_numeric = records
        .peek()
        .map(|record| {
            record
                .fields
                .iter()
                .all(|field| field.trim().parse::<f64>().is_ok())
        })
        .unwrap_or(false);

    let mut header: Option<Vec<String>> = None;
    if !first_is_numeric {
        if let Some(record) = records.next() {
            header = Some(
                record
                    .fields
                    .into_iter()
                    .map(|field| field.trim().to_string())
                    .collect(),
            );
        }
    }

    let mut values = Vec::new();
    let mut lines = Vec::new();
    for record in records {
        let mut fields = record.fields;
        let drop_label = fields
            .first()
            .map(|field| field.trim().parse::<f64>().is_err())
            .unwrap_or(false);
        if drop_label {
            fields.remove(0);
        }
        let mut row = Vec::with_capacity(fields.len());
        for raw in &fields {
            let value: f64 = raw.trim().parse().map_err(|_| SpkError::Csv {
                line: record.line,
                message: format!("expected a number, found '{}'", raw.trim()),
            })?;
            row.push(value);
        }
        values.push(row);
        lines.push(record.line);
    }

    let width = values.first().map(|row| row.len()).unwrap_or(0);
    let labels = match header {
        Some(mut labels) => {
            if labels.len() == width + 1 {
                labels.remove(0);
            }
            labels
        }
        None => (1..=width).map(|index| format!("C{index}")).collect(),
    };

    Ok(NumericMatrix {
        labels,
        values,
        lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(input: &str) -> Vec<Vec<String>> {
        parse_records(input)
            .unwrap()
            .into_iter()
            .map(|record| record.fields)
            .collect()
    }

    #[test]
    fn parses_plain_rows() {
        assert_eq!(
            fields("a,b,c\n1,2,3\n"),
            vec![
                vec!["a".to_string(), "b".to_string(), "c".to_string()],
                vec!["1".to_string(), "2".to_string(), "3".to_string()]
            ]
        );
    }

    #[test]
    fn parses_last_row_without_newline() {
        assert_eq!(fields("a,b\n1,2"), vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["1".to_string(), "2".to_string()]
        ]);
    }

    #[test]
    fn handles_crlf() {
        assert_eq!(fields("a,b\r\n1,2\r\n"), vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["1".to_string(), "2".to_string()]
        ]);
    }

    #[test]
    fn keeps_quoted_commas() {
        assert_eq!(
            fields("\"Laptop, Pro\",10\n"),
            vec![vec!["Laptop, Pro".to_string(), "10".to_string()]]
        );
    }

    #[test]
    fn unescapes_double_quotes() {
        assert_eq!(
            fields("\"say \"\"hi\"\"\",1\n"),
            vec![vec!["say \"hi\"".to_string(), "1".to_string()]]
        );
    }

    #[test]
    fn keeps_newlines_inside_quotes() {
        assert_eq!(
            fields("\"line1\nline2\",2\n"),
            vec![vec!["line1\nline2".to_string(), "2".to_string()]]
        );
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let records = parse_records("# a comment\n\na,b\n\n1,2\n").unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].line, 3);
        assert_eq!(records[1].line, 5);
    }

    #[test]
    fn empty_fields_are_preserved() {
        assert_eq!(
            fields("a,,c\n"),
            vec![vec!["a".to_string(), String::new(), "c".to_string()]]
        );
    }

    #[test]
    fn rejects_unterminated_quote() {
        let error = parse_records("\"oops,1\n").unwrap_err();
        assert!(matches!(error, SpkError::Csv { line: 1, .. }));
    }

    #[test]
    fn table_splits_header_and_rows() {
        let table = CsvTable::parse("# x\nalt,a,b\nA1,1,2\n").unwrap();
        assert_eq!(table.header, vec!["alt", "a", "b"]);
        assert_eq!(table.len(), 1);
        assert!(!table.is_empty());
    }

    #[test]
    fn table_rejects_empty_input() {
        assert_eq!(CsvTable::parse("   \n\n"), Err(SpkError::CsvEmpty));
    }

    #[test]
    fn numeric_matrix_with_header_and_labels() {
        let matrix = parse_numeric_matrix(",A,B,C\nA,1,3,5\nB,0.3333,1,3\nC,0.2,0.3333,1\n").unwrap();
        assert_eq!(matrix.labels, vec!["A", "B", "C"]);
        assert_eq!(matrix.values.len(), 3);
        assert_eq!(matrix.values[0], vec![1.0, 3.0, 5.0]);
        assert_eq!(matrix.lines[1], 3);
    }

    #[test]
    fn numeric_matrix_without_header() {
        let matrix = parse_numeric_matrix("1,2\n3,4\n").unwrap();
        assert_eq!(matrix.labels, vec!["C1", "C2"]);
        assert_eq!(matrix.values, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
    }

    #[test]
    fn numeric_matrix_rejects_non_numeric_body() {
        let error = parse_numeric_matrix("a,b\nx,oops\n").unwrap_err();
        assert!(matches!(error, SpkError::Csv { line: 2, .. }));
    }
}

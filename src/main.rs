//! Command line interface for `spk-core`.

use std::env;
use std::fs;
use std::process::ExitCode;

use spk_core::criteria::CriterionKind;
use spk_core::csv::{parse_numeric_matrix, CsvTable};
use spk_core::error::SpkError;
use spk_core::matrix::DecisionMatrix;
use spk_core::methods::ahp::ahp_weights;
use spk_core::methods::saw::saw;
use spk_core::methods::topsis::topsis;
use spk_core::ranking::{rank, Ranked};
use spk_core::report::Report;

/// Bundled demo data, also available as `examples/data.csv`.
const DEMO_CSV: &str = include_str!("../examples/data.csv");
/// Demo criterion weights (harga, kualitas, pengiriman, layanan).
const DEMO_WEIGHTS: [f64; 4] = [0.35, 0.30, 0.20, 0.15];
/// Demo criterion directions: harga is a cost, the rest are benefits.
const DEMO_KINDS: [bool; 4] = [false, true, true, true];
/// Demo pairwise comparison matrix for AHP (same criterion order).
const DEMO_PAIRWISE: [[f64; 4]; 4] = [
    [1.0, 3.0, 5.0, 7.0],
    [0.3333333333333333, 1.0, 3.0, 5.0],
    [0.2, 0.3333333333333333, 1.0, 3.0],
    [0.14285714285714285, 0.2, 0.3333333333333333, 1.0],
];

const USAGE: &str = "\
spk-core - decision support toolkit (TOPSIS, SAW, AHP)

USAGE:
    spk-core <COMMAND> [OPTIONS]

COMMANDS:
    topsis    Rank alternatives with TOPSIS
    saw       Rank alternatives with Simple Additive Weighting
    ahp       Derive priority weights from a pairwise comparison matrix
    demo      Run every method on the bundled example data

OPTIONS:
    --input <PATH>      CSV file with the decision matrix (required for topsis/saw/ahp)
    --weights <LIST>    Comma separated criterion weights, e.g. 0.35,0.30,0.20,0.15
    --benefit <LIST>    Comma separated 1/0 flags (1 = benefit, 0 = cost), e.g. 1,0,1
    --report <PATH>     Write a Markdown report to PATH
    -h, --help          Print this help

EXAMPLES:
    spk-core topsis --input examples/data.csv --weights 0.35,0.30,0.20,0.15 --benefit 0,1,1,1
    spk-core saw --input examples/data.csv --weights 0.35,0.30,0.20,0.15 --benefit 0,1,1,1 --report report.md
    spk-core ahp --input examples/pairwise.csv
    spk-core demo
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), SpkError> {
    let command = args[0].as_str();
    let options = Options::parse(&args[1..])?;
    match command {
        "topsis" => run_ranking(&options, Method::Topsis),
        "saw" => run_ranking(&options, Method::Saw),
        "ahp" => run_ahp(&options),
        "demo" => run_demo(&options),
        other => Err(SpkError::InvalidArgument {
            name: "command".to_string(),
            value: format!("unknown command '{other}'"),
        }),
    }
}

#[derive(Debug, Clone, Copy)]
enum Method {
    Topsis,
    Saw,
}

impl Method {
    fn label(self) -> &'static str {
        match self {
            Method::Topsis => "TOPSIS",
            Method::Saw => "SAW",
        }
    }
}

#[derive(Debug, Default, Clone)]
struct Options {
    input: Option<String>,
    weights: Option<Vec<f64>>,
    benefit: Option<Vec<bool>>,
    report: Option<String>,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, SpkError> {
        let mut options = Options::default();
        let mut index = 0;
        while index < args.len() {
            let argument = &args[index];
            let (flag, inline_value) = match argument.split_once('=') {
                Some((flag, value)) => (flag.to_string(), Some(value.to_string())),
                None => (argument.clone(), None),
            };
            let value = match inline_value {
                Some(value) => value,
                None => {
                    index += 1;
                    args.get(index).cloned().ok_or_else(|| SpkError::InvalidArgument {
                        name: flag.clone(),
                        value: "missing value".to_string(),
                    })?
                }
            };
            match flag.as_str() {
                "--input" => options.input = Some(value),
                "--weights" => options.weights = Some(parse_number_list(&value, "--weights")?),
                "--benefit" => options.benefit = Some(parse_flag_list(&value)?),
                "--report" => options.report = Some(value),
                other => {
                    return Err(SpkError::InvalidArgument {
                        name: other.to_string(),
                        value: "unknown option".to_string(),
                    })
                }
            }
            index += 1;
        }
        Ok(options)
    }

    fn input_path(&self) -> Result<String, SpkError> {
        self.input.clone().ok_or_else(|| SpkError::InvalidArgument {
            name: "--input".to_string(),
            value: "a CSV path is required for this command".to_string(),
        })
    }
}

fn parse_number_list(raw: &str, flag: &str) -> Result<Vec<f64>, SpkError> {
    raw.split(',')
        .map(|item| {
            let item = item.trim();
            item.parse::<f64>().map_err(|_| SpkError::InvalidArgument {
                name: flag.to_string(),
                value: format!("'{item}' is not a number"),
            })
        })
        .collect()
}

fn parse_flag_list(raw: &str) -> Result<Vec<bool>, SpkError> {
    raw.split(',')
        .map(|item| match item.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "benefit" => Ok(true),
            "0" | "false" | "cost" => Ok(false),
            other => Err(SpkError::InvalidArgument {
                name: "--benefit".to_string(),
                value: format!("'{other}' is not a flag (use 1/0, true/false or benefit/cost)"),
            }),
        })
        .collect()
}

fn read_input(path: &str) -> Result<String, SpkError> {
    fs::read_to_string(path).map_err(|error| SpkError::Io {
        path: path.to_string(),
        message: error.to_string(),
    })
}

fn write_report(path: &str, markdown: &str) -> Result<(), SpkError> {
    fs::write(path, markdown).map_err(|error| SpkError::Io {
        path: path.to_string(),
        message: error.to_string(),
    })?;
    println!("Markdown report written to {path}");
    Ok(())
}

fn print_ranking(method: &str, ranking: &[Ranked]) {
    println!("== {method} ranking ==");
    println!("{:<5} {:<26} {:>12}", "Rank", "Alternative", "Score");
    for (index, item) in ranking.iter().enumerate() {
        println!(
            "{:<5} {:<26} {:>12.6}",
            index + 1,
            item.alternative,
            item.score
        );
    }
    println!();
}

fn print_weights(labels: &[String], weights: &[f64]) {
    let ranking = rank(labels.iter().cloned().zip(weights.iter().copied()));
    println!("== AHP priority weights ==");
    println!("{:<5} {:<26} {:>12}", "Rank", "Criterion", "Weight");
    for (index, item) in ranking.iter().enumerate() {
        println!(
            "{:<5} {:<26} {:>12.6}",
            index + 1,
            item.alternative,
            item.score
        );
    }
    println!();
}

fn run_ranking(options: &Options, method: Method) -> Result<(), SpkError> {
    let path = options.input_path()?;
    let text = read_input(&path)?;
    let table = CsvTable::parse(&text)?;
    let criteria_count = table.header.len().saturating_sub(1);
    let weights = options
        .weights
        .clone()
        .unwrap_or_else(|| vec![1.0; criteria_count]);
    let kinds: Vec<CriterionKind> = options
        .benefit
        .clone()
        .unwrap_or_else(|| vec![true; criteria_count])
        .into_iter()
        .map(CriterionKind::from_flag)
        .collect();
    let matrix = DecisionMatrix::from_csv(&text, &weights, &kinds)?;

    match method {
        Method::Topsis => {
            let result = topsis(&matrix)?;
            print_ranking(method.label(), &result.ranking);
            if let Some(report_path) = &options.report {
                write_report(report_path, &Report::for_topsis(&matrix, &result).to_markdown())?;
            }
        }
        Method::Saw => {
            let result = saw(&matrix)?;
            print_ranking(method.label(), &result.ranking);
            if let Some(report_path) = &options.report {
                write_report(report_path, &Report::for_saw(&matrix, &result).to_markdown())?;
            }
        }
    }
    Ok(())
}

fn run_ahp(options: &Options) -> Result<(), SpkError> {
    let path = options.input_path()?;
    let text = read_input(&path)?;
    let numeric = parse_numeric_matrix(&text)?;
    let result = ahp_weights(&numeric.values)?;
    if !result.is_consistent {
        eprintln!(
            "warning: consistency ratio {:.4} is above 0.10; the pairwise judgements should be revised",
            result.consistency_ratio
        );
    }
    print_weights(&numeric.labels, &result.weights);
    println!("lambda max = {:.6}", result.lambda_max);
    println!("consistency index (CI) = {:.6}", result.consistency_index);
    println!(
        "consistency ratio (CR) = {:.6} ({})",
        result.consistency_ratio,
        if result.is_consistent {
            "consistent"
        } else {
            "inconsistent"
        }
    );
    println!();
    if let Some(report_path) = &options.report {
        write_report(report_path, &Report::for_ahp(&numeric.labels, &result).to_markdown())?;
    }
    Ok(())
}

fn run_demo(options: &Options) -> Result<(), SpkError> {
    println!("spk-core demo - using the bundled examples/data.csv");
    println!("criteria: harga (cost), kualitas, pengiriman, layanan (benefit)");
    println!("weights: {:?}\n", DEMO_WEIGHTS);

    let kinds: Vec<CriterionKind> = DEMO_KINDS.iter().map(|flag| CriterionKind::from_flag(*flag)).collect();
    let matrix = DecisionMatrix::from_csv(DEMO_CSV, &DEMO_WEIGHTS, &kinds)?;

    let topsis_result = topsis(&matrix)?;
    print_ranking("TOPSIS", &topsis_result.ranking);

    let saw_result = saw(&matrix)?;
    print_ranking("SAW", &saw_result.ranking);

    let pairwise: Vec<Vec<f64>> = DEMO_PAIRWISE.iter().map(|row| row.to_vec()).collect();
    let ahp_result = ahp_weights(&pairwise)?;
    let labels: Vec<String> = matrix
        .criteria
        .iter()
        .map(|criterion| criterion.name.clone())
        .collect();
    print_weights(&labels, &ahp_result.weights);
    println!(
        "consistency ratio (CR) = {:.6} ({})",
        ahp_result.consistency_ratio,
        if ahp_result.is_consistent {
            "consistent"
        } else {
            "inconsistent"
        }
    );
    println!();

    if let Some(report_path) = &options.report {
        let mut markdown = String::new();
        markdown.push_str(&Report::for_topsis(&matrix, &topsis_result).to_markdown());
        markdown.push('\n');
        markdown.push_str(&Report::for_saw(&matrix, &saw_result).to_markdown());
        markdown.push('\n');
        markdown.push_str(&Report::for_ahp(&labels, &ahp_result).to_markdown());
        write_report(report_path, &markdown)?;
    }
    Ok(())
}

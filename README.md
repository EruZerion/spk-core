# spk-core

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Dependencies: none](https://img.shields.io/badge/dependencies-none-brightgreen.svg)](Cargo.toml)

A small, dependency-free Rust library and command line tool for **SPK**
(*Sistem Pendukung Keputusan* / decision support systems) built on classical
multi-criteria decision making (MCDM) methods:

* **TOPSIS** - rank alternatives by their distance to an ideal solution.
* **SAW** - Simple Additive Weighting (a normalised weighted sum).
* **AHP** - Analytic Hierarchy Process, for deriving criterion weights from
  pairwise comparisons and checking whether those judgements are consistent.

It reads a decision matrix from CSV, validates it, runs a method and can emit a
Markdown report. Everything is `std`-only: no external crates, no network
access, no build scripts, works fully offline.

## 📸 Preview

![Preview spk-core](docs/preview-spk-core.png)

Contoh keluaran (dari dokumentasi repo).

## Why this project

Multi-criteria decision support is the backbone of many real information
systems: supplier selection, employee appraisal, scholarship award, site
selection, product ranking. TOPSIS and SAW are the two methods most often used
in Indonesian SPK research, and AHP is commonly paired with them to obtain the
criterion weights.

`spk-core` is meant as a readable reference implementation: the maths is
documented formula by formula, the code has no hidden dependencies, and the
numbers are covered by tests with hand-computed expectations. It is also
directly usable as the calculation engine of a larger SPK application
(web service, desktop app or thesis prototype) and as a CLI for quick
experiments.

## Installation

```bash
# from a checkout
cargo build --release
cargo run -- demo

# as a library dependency (path or git)
# [dependencies]
# spk-core = { path = "../spk-core" }
```

No external crates are required, so a normal `cargo build` works offline.

## CLI usage

```
spk-core <COMMAND> [OPTIONS]

COMMANDS
  topsis    Rank alternatives with TOPSIS
  saw       Rank alternatives with Simple Additive Weighting
  ahp       Derive priority weights from a pairwise comparison matrix
  demo      Run every method on the bundled example data

OPTIONS
  --input <PATH>      CSV file with the decision matrix (required for topsis/saw/ahp)
  --weights <LIST>    Comma separated criterion weights, e.g. 0.35,0.30,0.20,0.15
  --benefit <LIST>    Comma separated 1/0 flags (1 = benefit, 0 = cost)
  --report <PATH>     Write a Markdown report to PATH
  -h, --help          Print this help
```

### TOPSIS

```bash
cargo run -- topsis \
  --input examples/data.csv \
  --weights 0.35,0.30,0.20,0.15 \
  --benefit 0,1,1,1 \
  --report topsis-report.md
```

```
== TOPSIS ranking ==
Rank  Alternative                       Score
1     Laptop B                       0.661291
2     Laptop A                       0.553650
3     Laptop D                       0.537005
4     Laptop C                       0.396982
```

### SAW

```bash
cargo run -- saw --input examples/data.csv --weights 0.35,0.30,0.20,0.15 --benefit 0,1,1,1
```

### AHP

```bash
cargo run -- ahp --input examples/pairwise.csv
```

```
== AHP priority weights ==
Rank  Criterion                        Weight
1     harga                          0.563813
2     kualitas                       0.263378
3     pengiriman                     0.117786
4     layanan                        0.055022

lambda max = 4.116934
consistency index (CI) = 0.038978
consistency ratio (CR) = 0.043309 (consistent)
```

If `CR > 0.1` the CLI prints a warning on stderr: the judgements are too
inconsistent to be trusted and should be revised.

### Demo

```bash
cargo run -- demo                 # runs TOPSIS, SAW and AHP on the bundled data
cargo run -- demo --report demo.md  # ... and writes a combined Markdown report
```

`--weights` defaults to equal weights and `--benefit` defaults to every
criterion being a benefit, so `cargo run -- saw --input examples/data.csv`
works with no extra flags.

## CSV format

The decision matrix is a plain CSV file:

```csv
# comments start with '#' and are ignored
alternative,harga,kualitas,pengiriman,layanan
Laptop A,12000000,8,4,7
Laptop B,9500000,7,5,6
Laptop C,15000000,9,3,8
Laptop D,10500000,6,4,9
```

* The first column holds the alternative names; the header field for it is only
  a label and can be anything (here `alternative`).
* Every other column is one criterion; its header is the criterion name.
* Values must be numbers (`f64`), and every row must have the same width.
* Quoted fields (`"Laptop, Pro"`), escaped quotes (`""`), CRLF line endings and
  blank lines are all supported.
* Weights and benefit/cost directions are supplied on the command line (or as
  arguments to the library), not inside the CSV.

For AHP the input is a pairwise comparison matrix on Saaty's 1-9 scale, with
optional row/column labels:

```csv
,harga,kualitas,pengiriman,layanan
harga,1,3,5,7
kualitas,0.3333333333333333,1,3,5
pengiriman,0.2,0.3333333333333333,1,3
layanan,0.14285714285714285,0.2,0.3333333333333333,1
```

Fractional judgements are written as decimals (`1/3` is `0.3333...`).

## Library usage

```rust
use spk_core::{topsis, saw, Criterion, CriterionKind, DecisionMatrix, Report};

fn main() -> Result<(), spk_core::SpkError> {
    // Alternatives x criteria, with names, weights and directions.
    let matrix = DecisionMatrix::from_rows(
        vec!["Laptop A".to_string(), "Laptop B".to_string()],
        vec![
            Criterion::new("harga", 0.4, CriterionKind::Cost),
            Criterion::new("kualitas", 0.6, CriterionKind::Benefit),
        ],
        vec![vec![12_000_000.0, 8.0], vec![9_500_000.0, 7.0]],
    )?;

    let topsis_result = topsis(&matrix)?;
    println!("best (TOPSIS): {}", topsis_result.ranking[0].alternative);

    let saw_result = saw(&matrix)?;
    println!("best (SAW):    {}", saw_result.ranking[0].alternative);

    // Markdown report, ready to paste into a document.
    let markdown = Report::for_topsis(&matrix, &topsis_result).to_markdown();
    print!("{markdown}");
    Ok(())
}
```

Reading a CSV file into a matrix:

```rust
use spk_core::{CriterionKind, DecisionMatrix};

let text = std::fs::read_to_string("examples/data.csv").unwrap();
let matrix = DecisionMatrix::from_csv(
    &text,
    &[0.35, 0.30, 0.20, 0.15],
    &[
        CriterionKind::Cost,
        CriterionKind::Benefit,
        CriterionKind::Benefit,
        CriterionKind::Benefit,
    ],
)
.unwrap();
```

AHP weights:

```rust
use spk_core::ahp_weights;

let pairwise = vec![
    vec![1.0, 3.0, 5.0],
    vec![1.0 / 3.0, 1.0, 3.0],
    vec![1.0 / 5.0, 1.0 / 3.0, 1.0],
];
let result = ahp_weights(&pairwise).unwrap();
assert!(result.is_consistent);           // CR = 0.0332 <= 0.1
println!("{:?}", result.weights);         // [0.637, 0.258, 0.105]
```

## The methods in one page

Let `x_ij` be the value of alternative `i` for criterion `j`, `w_j` the
criterion weight (finite, `> 0`) and `n` the number of alternatives.

**TOPSIS**

1. Normalise: `r_ij = x_ij / sqrt(sum_k x_kj^2)`
2. Weight: `v_ij = w_j r_ij`
3. Ideal solutions: `A+ = { max_i v_ij for benefit, min_i v_ij for cost }`,
   `A- = { min_i v_ij for benefit, max_i v_ij for cost }`
4. Distances: `D+_i = sqrt(sum_j (v_ij - A+_j)^2)`, `D-_i = sqrt(sum_j (v_ij - A-_j)^2)`
5. Closeness: `Ci = D- / (D+ + D-)`, rank by `Ci` descending.

**SAW**

1. Normalise: benefit `n_ij = x_ij / max_i x_ij`, cost `n_ij = min_i x_ij / x_ij`
2. Score: `S_i = sum_j w_j n_ij`, rank by `S_i` descending.

**AHP**

1. Row geometric mean: `g_i = (prod_j a_ij)^(1/n)`
2. Weights: `w_i = g_i / sum_k g_k`
3. `lambda_max = mean_i((A w)_i / w_i)`, `CI = (lambda_max - n) / (n - 1)`,
   `CR = CI / RI(n)` with `RI = [0, 0, 0.58, 0.90, 1.12, 1.24, 1.32, 1.41, 1.45, 1.49]`
4. Accept the judgements when `CR <= 0.1`.

A full worked example (with every intermediate matrix) lives in
[docs/method.md](docs/method.md).

## Project structure

```
spk-core/
├── Cargo.toml
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── SECURITY.md
├── CODE_OF_CONDUCT.md
├── docs/
│   └── method.md          # the maths, with a worked example
├── examples/
│   ├── data.csv           # dummy decision matrix
│   └── pairwise.csv       # dummy AHP pairwise matrix
├── src/
│   ├── lib.rs             # public API and re-exports
│   ├── main.rs            # CLI (topsis | saw | ahp | demo)
│   ├── error.rs           # SpkError (std::error::Error, no thiserror)
│   ├── criteria.rs        # Criterion, CriterionKind, validation
│   ├── matrix.rs          # DecisionMatrix, CSV -> matrix
│   ├── csv.rs             # small correct CSV parser
│   ├── ranking.rs         # Ranked, deterministic sort
│   ├── report.rs          # Markdown reports
│   └── methods/
│       ├── mod.rs
│       ├── topsis.rs
│       ├── saw.rs
│       └── ahp.rs
└── tests/
    └── integration.rs     # hand-computed end-to-end cases
```

## Testing

```bash
cargo test            # unit tests, integration tests and doc tests
cargo test -- --nocapture
cargo clippy          # optional, needs the clippy component
cargo fmt --check     # optional, needs rustfmt
```

On this machine Rust is installed but not on `PATH` by default, so prefix the
command with:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Test counts: 56 unit tests, 17 integration tests and 1 doc test. The integration
tests document their arithmetic in comments, so a failing assertion can be
checked by hand.

## Roadmap

* [ ] Additional methods: VIKOR, ELECTRE, WP (Weighted Product), Promethee.
* [ ] JSON output for the CLI (`--format json`) to ease integration with web backends.
* [ ] Feed AHP-derived weights directly into TOPSIS/SAW (`ahp --export-weights`).
* [ ] Sensitivity analysis: how the ranking changes when a weight moves.
* [ ] Group decision making (aggregate several pairwise matrices).
* [ ] Optional `serde` feature for (de)serialisation.

## Educational disclaimer

This project is an educational and research tool. The implementations follow
the textbook definitions of the methods, but real decisions also depend on data
quality, criterion choice and stakeholder judgement. Do not rely on the output
as the sole basis for a consequential decision.

## License

MIT - see [LICENSE](LICENSE). Copyright (c) 2026 EruZerion.

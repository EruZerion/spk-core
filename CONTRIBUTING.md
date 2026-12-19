# Contributing to spk-core

Thanks for considering a contribution. This project is small on purpose, and
the rules below keep it that way.

## Before you start

* Open an issue describing the bug or the feature, so the design can be agreed
  on before code is written.
* For a bug, include the input (CSV snippet, weights, flags) and the output you
  expected versus the output you got.

## Ground rules

1. **Zero dependencies.** The library must keep compiling with `std` only.
   A pull request that adds an external crate will not be merged, except behind
   an optional, default-off Cargo feature discussed in an issue.
2. **Never claim a test passed without running it.** Paste the `cargo test`
   summary in the pull request description.
3. **Document the maths.** New methods need a doc comment with the formulas and
   an entry in `docs/method.md`, plus a worked example.
4. **Tests with hand-computed numbers.** Expected values must be reproducible
   by hand and explained in a comment.
5. **No real personal data.** Examples and tests use dummy data only.

## Development workflow

```bash
export PATH="$HOME/.cargo/bin:$PATH"   # Windows: cargo is not on PATH by default
cargo build
cargo test
cargo fmt             # if rustfmt is installed
cargo clippy -- -D warnings   # if clippy is installed
```

## Style

* `rustdoc` on every public item (`missing_docs` friendly).
* Errors go through `SpkError`; no panics on user input.
* Prefer small pure functions in `src/methods/*` and keep the CLI thin.
* No `unsafe` code.

## Commit messages

Conventional Commits are welcome, e.g.:

```
feat(topsis): add sensitivity analysis
fix(csv): handle CRLF inside quoted fields
docs(readme): clarify the --benefit flag
```

## Code of conduct

By participating you agree to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## License

Contributions are licensed under the MIT license, as described in
[LICENSE](LICENSE).

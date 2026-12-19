# Security policy

## Supported versions

This project is pre-1.0; security fixes are applied to the latest release on
the `main` branch.

| Version | Supported |
|---------|-----------|
| 0.1.x   | yes       |

## Reporting a vulnerability

Please **do not** open a public issue for a security problem.

Report it privately through GitHub's "Report a vulnerability" advisory feature
on the repository's *Security* tab, or by e-mail to the maintainer address
listed on the GitHub profile of `@EruZerion`.

Please include:

* the affected version or commit,
* a minimal reproduction (input file, command),
* the impact you observed (panic, denial of service, resource exhaustion, ...).

You can expect an acknowledgement within a few days. Once the issue is
confirmed, a fix and an advisory will be prepared before the details are made
public.

## Scope and threat model

`spk-core` is a local, offline computation library and CLI:

* it does not open network connections;
* it reads only the CSV files it is given and writes only the report path it is
  given;
* it has no external dependencies, so there is no third-party supply chain.

Issues that are in scope are mainly:

* panics or hangs triggered by malformed input (CSV, weights, pairwise matrix),
* integer or float edge cases producing invalid results,
* path handling problems in the CLI.

Out of scope: the accuracy of the mathematical methods themselves (please open
a normal issue instead), and anything requiring an already compromised machine.

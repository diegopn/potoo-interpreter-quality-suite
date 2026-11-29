<p align="center">
  <img src="https://diegopn.github.io/potoo-site/src/assets/images/language-interpreter-icon.svg?v=1c651ca7" alt="Potoo IDE language interpreter icon" width="120" />
</p>

<h1 align="center">Potoo Interpreter Quality Suite</h1>

<p align="center">A centralized behavioral test suite for the Rust interpreters maintained in the Potoo projects.</p>

<p align="center">
  <a href="https://github.com/diegopn/potoo-interpreter-quality-suite/actions/workflows/ci.yml">CI</a> ·
  <a href="#interpreter-repositories">Interpreter repositories</a> ·
  <a href="https://diegopn.github.io/potoo-site/">Potoo project website</a>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white"></a>
  <a href="https://doc.rust-lang.org/cargo/"><img alt="Cargo" src="https://img.shields.io/badge/Cargo-DEA584?style=for-the-badge&logo=rust&logoColor=white"></a>
  <a href="https://github.com/diegopn/potoo-interpreter-quality-suite/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/diegopn/potoo-interpreter-quality-suite/actions/workflows/ci.yml/badge.svg"></a>
</p>

This repository keeps the test runner, interpreter profiles, and language-specific cases in one place. It builds the selected interpreter from its checked-out source, runs bounded programs, and compares their exit status, output, and diagnostics with expected results.

Passing cases show that the tested behaviors match those expectations; they do not prove that an interpreter is correct or fully compatible with its language.

## Interpreter status

The suite currently has 20 runnable profiles. Karel, Glossa, and Robot Karol are pending because their repositories do not yet contain executable language implementations. A pending profile is never counted as passing.

| Interpreter | Profile | Initial case groups |
| --- | --- | --- |
| AlgoBox | Active, advisory | Output, stdin, diagnostics |
| AP CSP pseudocode | Active, advisory | Output, stdin, diagnostics |
| Cambridge pseudocode | Active, advisory | Output, stdin, diagnostics |
| C0 | Active, advisory | Output, stdin, diagnostics |
| Calango | Active, advisory | Output, stdin, diagnostics, Unicode |
| Égua | Active, advisory | Output, diagnostics, Unicode |
| G-Portugol | Active, advisory | Output, stdin, diagnostics, Unicode |
| Glossa | Pending | Parser and runtime are not implemented yet |
| Hedy | Active, advisory | Output, stdin, diagnostics |
| Jeem | Active, advisory | Output, stdin, diagnostics |
| Kalimat | Active, advisory | Output, stdin, diagnostics |
| Karel | Pending | Parser and runtime are not implemented yet |
| Kumir | Active, advisory | Output, stdin, diagnostics |
| Linotte | Active, advisory | Output, stdin, diagnostics, Unicode |
| LSE | Active, advisory | Output, stdin, diagnostics |
| Logic Basic | Active, advisory | Output, stdin, diagnostics, Unicode, negative values |
| Portugol Mapler | Active, advisory | Output, stdin, diagnostics, Unicode, timeout, output limit |
| Portugol Studio 2 | Active, advisory | Output, stdin, diagnostics, Unicode, numeric boundaries |
| Potigol | Active, advisory | Output, stdin, diagnostics, Unicode, numeric boundaries |
| PSeInt | Active, advisory | Output, stdin, diagnostics, Unicode, numeric boundaries |
| Robot Karol | Pending | Language implementation and runtime are not implemented yet |
| SL | Active, advisory | Output, stdin, diagnostics |
| VisuAlg | Active, advisory | Output, stdin, diagnostics, Unicode, numeric boundaries |

Profiles start in advisory mode. A profile should become blocking only after its passing baseline has been reviewed and accepted.

## Local use

Install Rust 1.93 or later, then run these commands from the repository root:

```sh
cargo run --locked -- validate
cargo run --locked -- profiles
cargo run --locked -- run --profile mapler --project ../potoo-portugol-mapler-interpreter
```

`validate` checks profile and case data. `profiles` lists active, pending, advisory, and blocking profiles. `run` builds the selected interpreter checkout and runs that profile's cases. Use `--root <path>` to point the runner at a different suite checkout.

Cases cover representative outputs, standard input, diagnostics, Unicode, numeric boundaries, timeouts, and output limits where applicable. Each case has a stable ID and feature label. Expected behavior is language-specific; the suite does not assume all interpreters implement the same syntax.

## GitHub Actions

Interpreter caller workflows run on pull requests targeting `develop` and pushes to `develop`. The reusable workflow checks out the pull request's interpreter revision and this suite at an immutable commit SHA. It uses read-only repository permissions and does not replace the interpreters' existing CI.

This repository's CI runs the suite's own tests and validates profiles on Linux, Windows, and macOS. A scheduled and manually triggered workflow runs active profiles against interpreter default branches and reports Karel, Glossa, and Robot Karol as pending.

Execution time and captured output are bounded. The runner does not provide an operating-system sandbox or strict memory isolation for interpreter programs.

## Interpreter repositories

The documentation links point to the Potoo manuals. Glossa and Robot Karol have pending registry entries because their interpreter repositories are scaffolds without executable language implementations.

| Interpreter | Repository | Documentation | Suite profile |
| --- | --- | --- | --- |
| AlgoBox | [GitHub](https://github.com/diegopn/potoo-algobox-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/algobox/) | Active |
| AP CSP pseudocode | [GitHub](https://github.com/diegopn/potoo-ap-csp-pseudocode-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/ap-csp-pseudocode/) | Active |
| C0 | [GitHub](https://github.com/diegopn/potoo-c0-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/c0/) | Active |
| Calango | [GitHub](https://github.com/diegopn/potoo-calango-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/calango/) | Active |
| Cambridge pseudocode | [GitHub](https://github.com/diegopn/potoo-cambridge-pseudocode-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/cambridge-pseudocode/) | Active |
| Égua | [GitHub](https://github.com/diegopn/potoo-egua-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/egua/) | Active |
| Glossa | [GitHub](https://github.com/diegopn/potoo-glossa-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/glossa/) | Pending |
| G-Portugol | [GitHub](https://github.com/diegopn/potoo-gportugol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/g-portugol/) | Active |
| Hedy | [GitHub](https://github.com/diegopn/potoo-hedy-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/hedy/) | Active |
| Jeem | [GitHub](https://github.com/diegopn/potoo-jeem-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/jeem/) | Active |
| Kalimat | [GitHub](https://github.com/diegopn/potoo-kalimat-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/kalimat/) | Active |
| Karel | [GitHub](https://github.com/diegopn/potoo-karel-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/karel/) | Pending |
| Kumir | [GitHub](https://github.com/diegopn/potoo-kumir-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/kumir/) | Active |
| Linotte | [GitHub](https://github.com/diegopn/potoo-linotte-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/linotte/) | Active |
| Logic Basic | [GitHub](https://github.com/diegopn/potoo-logic-basic-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/logic-basic/) | Active |
| LSE | [GitHub](https://github.com/diegopn/potoo-lse-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/lse/) | Active |
| Portugol Mapler | [GitHub](https://github.com/diegopn/potoo-portugol-mapler-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/mapler/) | Active |
| Portugol Studio 2 | [GitHub](https://github.com/diegopn/potoo-portugol-studio-2-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/portugol-studio/) | Active |
| Potigol | [GitHub](https://github.com/diegopn/potoo-potigol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/potigol/) | Active |
| PSeInt | [GitHub](https://github.com/diegopn/potoo-pseint-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/pseint/) | Active |
| Robot Karol | [GitHub](https://github.com/diegopn/potoo-robot-karol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/robot-karol/) | Pending |
| SL | [GitHub](https://github.com/diegopn/potoo-sl-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/sl/) | Active |
| VisuAlg | [GitHub](https://github.com/diegopn/potoo-portugol-visualg-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/visualg/) | Active |

## Project policies

- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Contributing](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

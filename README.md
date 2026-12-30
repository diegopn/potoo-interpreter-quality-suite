
Official CI and release builds target Linux x86_64 and Windows x86_64. macOS is no longer supported. Any macOS archives or instructions below refer to historical releases only.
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

Catch behavioral regressions in Potoo’s independent interpreters with a shared, language-aware test runner.

**Key features**

- Validate profile metadata and case definitions before execution.
- Build a selected interpreter checkout and run bounded, language-specific programs.
- Compare exit status, output, and diagnostics with expected results.
- Cover standard input, Unicode, numeric boundaries, timeouts, and output limits where applicable.
- Run locally or through reusable GitHub Actions workflows pinned to specific suite commits.

Passing cases show that the tested behaviors match those expectations; they do not prove that an interpreter is correct or fully compatible with its language.

## Interpreter status

The suite currently has 23 active profiles. Each profile has executable cases, but the corpus is an initial baseline rather than exhaustive language coverage.

The corpus includes operator-precedence cases for all profiles and additional checks for loops, references, recursion, and subprograms. Coverage is not exhaustive. The goal is to add cases for every behavior each interpreter declares as supported. Cases must follow that language's syntax and semantics; shared categories can be reused where the behavior is genuinely common.

The active profiles use blocking gates, so a failing case or build fails the caller workflow. New profiles may start in advisory mode until their baseline has been reviewed. Pending profiles cannot be blocking.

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

This repository’s CI checks formatting, runs the suite’s tests, and validates profiles on Linux, Windows, and macOS on pushes and pull requests targeting main or develop. A scheduled and manually triggered workflow runs active profiles against interpreter default branches.

Execution time and captured output are bounded. The runner does not provide an operating-system sandbox or strict memory isolation for interpreter programs.

## Interpreter repositories

The documentation links point to the Potoo manuals. All listed profiles have executable interpreter repositories and a runnable baseline in this suite.

| Interpreter | Repository | Documentation | Suite profile |
| --- | --- | --- | --- |
| AlgoBox | [GitHub](https://github.com/diegopn/potoo-algobox-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/algobox/) | Active |
| AP CSP pseudocode | [GitHub](https://github.com/diegopn/potoo-ap-csp-pseudocode-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/ap-csp-pseudocode/) | Active |
| C0 | [GitHub](https://github.com/diegopn/potoo-c0-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/c0/) | Active |
| Calango | [GitHub](https://github.com/diegopn/potoo-calango-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/calango/) | Active |
| Cambridge pseudocode | [GitHub](https://github.com/diegopn/potoo-cambridge-pseudocode-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/cambridge-pseudocode/) | Active |
| Égua | [GitHub](https://github.com/diegopn/potoo-egua-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/egua/) | Active |
| Glossa | [GitHub](https://github.com/diegopn/potoo-glossa-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/glossa/) | Active |
| G-Portugol | [GitHub](https://github.com/diegopn/potoo-gportugol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/g-portugol/) | Active |
| Hedy | [GitHub](https://github.com/diegopn/potoo-hedy-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/hedy/) | Active |
| Jeem | [GitHub](https://github.com/diegopn/potoo-jeem-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/jeem/) | Active |
| Kalimat | [GitHub](https://github.com/diegopn/potoo-kalimat-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/kalimat/) | Active |
| Karel | [GitHub](https://github.com/diegopn/potoo-karel-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/karel/) | Active |
| Kumir | [GitHub](https://github.com/diegopn/potoo-kumir-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/kumir/) | Active |
| Linotte | [GitHub](https://github.com/diegopn/potoo-linotte-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/linotte/) | Active |
| Logic Basic | [GitHub](https://github.com/diegopn/potoo-logic-basic-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/logic-basic/) | Active |
| LSE | [GitHub](https://github.com/diegopn/potoo-lse-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/lse/) | Active |
| Portugol Mapler | [GitHub](https://github.com/diegopn/potoo-portugol-mapler-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/mapler/) | Active |
| Portugol Studio 2 | [GitHub](https://github.com/diegopn/potoo-portugol-studio-2-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/portugol-studio/) | Active |
| Potigol | [GitHub](https://github.com/diegopn/potoo-potigol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/potigol/) | Active |
| PSeInt | [GitHub](https://github.com/diegopn/potoo-pseint-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/pseint/) | Active |
| Robot Karol | [GitHub](https://github.com/diegopn/potoo-robot-karol-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/robot-karol/) | Active |
| SL | [GitHub](https://github.com/diegopn/potoo-sl-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/sl/) | Active |
| VisuAlg | [GitHub](https://github.com/diegopn/potoo-portugol-visualg-interpreter) | [Manual](https://diegopn.github.io/potoo-site/manual/visualg/) | Active |

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

## Support

If this quality suite is useful in your work, you can support its continued development:

<p align="left">
  <a href="https://github.com/sponsors/diegopn"><img alt="Become a sponsor" src="https://img.shields.io/badge/Become_a_sponsor-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white"></a>
</p>

## Project policies

- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Contributing](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## DOI and citation

No Figshare DOI is assigned for this project. Use the repository's [main branch](https://github.com/diegopn/potoo-interpreter-quality-suite/tree/main) as the source.

Suggested reference (ABNT NBR 6023:2018):

> NASCIMENTO, Diego Pereira do. *Potoo Interpreter Quality Suite*. 2026. Programa de computador. Disponível em: https://github.com/diegopn/potoo-interpreter-quality-suite/tree/main. Acesso em: 3 dez. 2026.

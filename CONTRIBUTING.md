# Contributing

Contributions to the Potoo Interpreter Quality Suite are welcome, including bug reports, interpreter profiles, test cases, documentation, and code. By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). For vulnerabilities, follow [SECURITY.md](SECURITY.md) and do not report them publicly.

## Report a bug

Open an [issue](https://github.com/diegopn/potoo-interpreter-quality-suite/issues) with the suite commit, Rust version, operating system, profile and case ID, expected and actual behavior, and steps to reproduce the issue. Remove credentials, personal information, and unrelated project data.

## Development setup

Install Rust 1.93 or later. From the repository root, run:

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo run --locked -- validate
```

To run an interpreter profile locally, provide the interpreter's checkout path:

```sh
cargo run --locked -- run --profile mapler --project ../potoo-portugol-mapler-interpreter
```

## Pull requests

- Target `develop` for ongoing development; `main` is reserved for stable releases.
- Keep each pull request focused and describe the change and how to review it.
- List the verification commands you ran.
- Preserve copyright and license notices. Check license compatibility for third-party material and disclose added dependencies with their purpose and license.

## Test cases and profiles

- Keep cases small, deterministic, and specific to the documented behavior of one interpreter.
- Include a stable case ID, feature label, expected result, and reproduction details.
- Record a source and version for cases derived from external documentation or reference implementations.
- Do not change expected results only to make an existing interpreter defect pass; keep unresolved baseline failures visible.
- Keep profile commands and repository metadata aligned with the interpreter's current CLI and default branch.

## License for contributions

Contributions are distributed under the GNU General Public License version 3 or, at your option, any later version. See [LICENSE](LICENSE).

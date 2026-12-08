# Technical Blueprint

## Purpose and scope
The suite checks selected, documented behaviors across independent language interpreters. Passing cases show agreement with expectations; they do not establish complete correctness or compatibility.

## Repository structure
- profiles/ stores per-language build and execution settings.
- cases/ contains small programs and expected outcomes grouped by profile.
- src/ coordinates profile validation, interpreter preparation, bounded execution, and result comparison.
- coverage/ stores summaries derived from the case corpus.
- tests/ checks suite behavior and repository contracts.
- .github/workflows/ runs shared checks and reusable workflows.

## Execution model
A selected profile resolves its interpreter and execution command. Each case runs with configured limits; exit status, standard output, and diagnostics are compared with expected results. Cases cover boundaries such as input, Unicode, numeric values, timeouts, and output limits where supported.

## Extension and validation
Add a profile and its cases using existing conventions, validate metadata, and run relevant checks. Keep expected results explicit and language-aware; do not infer untested behavior from a passing case.

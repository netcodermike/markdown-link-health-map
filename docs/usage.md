# Using Markdown Link Health Map

## Quick start

Run `cargo run -- docs-directory`. Relative paths are resolved from each Markdown file. Paths outside the supplied root are flagged. Exit 0 means no issues in the supported subset; 1 means broken links; 2 means input/read errors.

## Supported workflow

1. Local inline Markdown link checks.
2. ATX heading anchors with duplicate suffixes.
3. Missing/out-of-root findings and nonzero exit status.

## Validation and troubleshooting

Run the commands in the README. Invalid inputs produce explicit errors rather than silently changing the requested operation. Browser audio requires a user gesture; microphone apps require HTTPS or localhost and permission. For file tools, supply supported input formats and writable output directories.

## Limitations

Small Markdown subset: inline links and ATX headings. Reference links, HTML anchors, complex nested-parenthesis URLs and complete CommonMark parsing are unsupported. No network requests.

Tests use synthetic fixtures. These tests do not certify hardware compatibility, real-world forecast quality, trained-model accuracy, or production suitability for every input.

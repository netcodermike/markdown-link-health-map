# Markdown Link Health Map

Check relative Markdown links and anchor targets locally without sending files to a remote crawler.

**Language:** Rust · **License:** MIT · **Data:** Local by default

## What it does

- Local inline Markdown link checks
- ATX heading anchors with duplicate suffixes
- Missing/out-of-root findings and nonzero exit status

## Requirements

Rust stable and Cargo.

## Install, validate, and run

```sh
cargo test
cargo run -- examples
```

Run `--help` where supported, or follow the examples in [docs/usage.md](docs/usage.md). Input files are never overwritten unless explicitly documented.

## Usage and examples

See [docs/usage.md](docs/usage.md) for a walkthrough and [docs/architecture.md](docs/architecture.md) for implementation details. Tests are deterministic and do not require an exchange, paid API, external model, microphone, or private data.

## Boundaries

Small Markdown subset: inline links and ATX headings. Reference links, HTML anchors, complex nested-parenthesis URLs and complete CommonMark parsing are unsupported. No network requests.

## Privacy

No analytics or accounts are built in. Local file tools process only the paths you supply. For model-server and weather apps, the interface and usage guide identify the destination and the data sent. Do not commit personal input files, model credentials, or generated recordings.

## Development

Run the validation commands above before submitting changes. GitHub Actions runs these checks on pushes and pull requests. See the workflow for the reproducible toolchain. A successful workflow verifies the tested paths; manual audio-device behavior is documented separately.

## <a b.md>

Check Markdown links and headings offline. Follow angle-bracket paths containing spaces and skip links inside fenced code examples.

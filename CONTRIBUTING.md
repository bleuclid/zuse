# Contributing to Zuse

You can [report an issue](https://github.com/bleuclid/zuse/issues/new) or fork the repository and open a pull request against `main`. Documentation fixes, failing examples and measurements of slowdowns are welcome.

For a bug, include the smallest example you can share, the expected and actual results, your Rust version, platform and enabled features. Use synthetic inputs if the original data is private.

## Repository layout

| Folder | What belongs here |
|---|---|
| [engine](engine/) | Optimization cycles, candidate selection and validation |
| [mcp](mcp/) | MCP server, crate search and opt-in feedback |
| [zuse-research](zuse-research/) | Rust library, Cargo command, profiles, examples and tests |
| [docs](docs/INDEX.md) | Guides, [benchmark evidence](docs/benchmarks/) and [README artwork](docs/art/) |
| [tools](tools/) | Repository checks, packaging and chart generation |

Run Cargo from the repository root. Register new integration tests and examples in [Cargo.toml](Cargo.toml) so Cargo finds them in the research. When optimizing Zuse itself, include `zuse-research/tests` in the engine’s `frozen` paths.

## Where to make a change

| Area | Start here | Check |
|---|---|---|
| Agent workflow | [Agent instructions](OPTIMIZE.md) and [engine](docs/ENGINE.md) | `cargo test --locked --release --manifest-path engine/Cargo.toml` |
| Zuse Research | [Library and features](docs/USAGE.md) | `cargo test --locked --release --all-features` |
| MCP connector | [Server and local tests](mcp/#verify-the-worker) | `cargo test --locked --manifest-path mcp/Cargo.toml` |
| Documentation or benchmarks | [Workload comparisons](zuse-research/README.md) and [benchmark methods](docs/BASELINES.md) | `cargo run --locked --manifest-path tools/Cargo.toml -- audit` |

## Before opening a pull request

1. Make one focused change on a branch in your fork. Explain which workload it affects.
2. Stage new files and run the checks for each area you touched. See [verification](docs/VERIFY.md) for the full checks.
3. Describe what you tested and any remaining limitations. Small documentation fixes need no benchmark.

## Performance changes

Compare against a released crate or standard Rust implementation with the same behavior. Verify outputs before timing. Include the CPU, toolchain, build flags, input sizes, commands and paired timings. Confirm the result on a separate input and report any regressions or memory costs. Credit upstream work and distinguish it from your changes.

Keep private inputs, credentials and build artifacts out of commits. Submit only work you have permission to contribute under the [applicable terms](NOTICE.md).

## File categories

Stage new paths, then run `cargo run --locked --manifest-path tools/Cargo.toml -- inventory --write` and include the updated [repository map](docs/FILES.md) with your change. If a file has no category, add a specific rule in [the inventory](tools/inventory.json). Run `cargo run --locked --manifest-path tools/Cargo.toml -- audit` before submitting.

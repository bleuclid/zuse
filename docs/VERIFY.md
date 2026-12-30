# Verify the checkout

Run commands from the repository root. Use Git, Rust 1.88+ for the library and current stable Rust for the MCP tests. Separate benchmark projects may require newer Rust versions.

## Choose the checks for your change

| Change | Command | What it checks |
|---|---|---|
| Documentation or catalog | `cargo run --locked --manifest-path scripts/Cargo.toml -- audit` | Tracked files, links, artwork, module tables and recorded benchmark results |
| Engine or feedback client | `cargo test --locked --release --manifest-path engine/Cargo.toml` | Rust tests including trial selection, routing and feedback validation |
| Hosted connector | `cargo test --locked --manifest-path mcp/Cargo.toml` | Search, consent checks and receipts with mock storage |
| Rust toolkit | `cargo test --locked --release --all-features` | Library, integration tests and examples covered by the test suite |
| Feature combinations | `cargo run --locked --manifest-path scripts/Cargo.toml -- check` | Individual features, optional JSON and routing builds, Rust tests, zio and zmap |
| Release candidate | `cargo run --locked --manifest-path scripts/Cargo.toml -- verify-release` | Repository audit, feature checks, patched parser, CLI, Cargo archive and source bundle |

Stage new files before auditing. Run the MCP tests separately from the release command. The optional [live connector checks](../mcp/#verify-the-worker) send public test queries.

## Verify the published results

Run `cargo run --locked --manifest-path scripts/Cargo.toml -- verify` to recalculate the [engine comparison](samples/zuse-engine/). Run the same command with `rounds` in place of `verify` to print the series plotted on the homepage. The audit checks the graph against the saved timings. The original workloads are outside the repository.

## Verify routing evidence

Run `cargo run --locked --manifest-path scripts/Cargo.toml -- suite routing` to check batch decisions. The full `check` command also recomputes the two profile tables embedded in the engine from the underlying paired measurements.

## Release checks

Use a clean checkout and current stable Rust. The upstream JSON stream test opens a temporary listener on `localhost:20000`. The Cargo archive needs local overrides for zio, zmap and the JSON parser. Distribute the full source tree and review the [usage terms](../NOTICE.md).

To exercise the installed command on synthetic data, run `cargo run --locked --manifest-path scripts/Cargo.toml -- verify-tuner`. This creates a small temporary project and four builds. It keeps its directory for inspection. Its purpose is to check the CLI and result format. A tiny synthetic program may show no improvement.

## Verify typed JSON packaging

Run `cargo run --locked --manifest-path scripts/Cargo.toml -- check-typed-json` to compare the bundled parser sources with a freshly patched serde_json 1.0.157 archive and run the [parser checks](TYPED-JSON.md). Check `cargo tree --locked --no-default-features -e normal` for a default build free of both parsers. Run `cargo run --locked --manifest-path scripts/Cargo.toml -- package-source` to build and test `target/package/zuse-source.tar.gz` in a fresh directory. The unpublished parser is a local dependency, so use the Git checkout or this source bundle. The root `.crate` alone loses that dependency path during Cargo packaging.

## Dependency patches

Work on a disposable copy of the exact dependency. Read its license and local instructions. Check the base files against [the input hashes](bases.tsv) when present. For each patch in the component's specified order, run `git apply --check /absolute/path/to/change.patch` and then `git apply /absolute/path/to/change.patch` in the disposable checkout. Stop if the check fails. Do not strip line endings, force application or chain alternatives. Install any generated data listed in the module guide. Rebuild and run the original tests, differential tests and an independent workload before considering use.

## Interpreting the data

Compare latency with latency, throughput with throughput and RSS with RSS. Larger application numbers come from separate experiments. Do not add the speedups or extrapolate one microbenchmark to the whole application.

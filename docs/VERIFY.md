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

Run `cargo run --locked --manifest-path scripts/Cargo.toml -- verify` to recalculate the [engine comparison](samples/zuse-engine/). The audit also checks the [six-program study](samples/selected-six-final/). Recomputing the published ratios uses saved timings. Running those applications again requires private fixtures.

## Release checks

Use a clean checkout and current stable Rust. The upstream JSON stream test opens a temporary listener on `localhost:20000`. The Cargo archive needs local overrides for zio, zmap and the JSON parser. Distribute the full source tree and review the [usage terms](../NOTICE.md).

To exercise the installed command on synthetic data, run `cargo run --locked --manifest-path scripts/Cargo.toml -- verify-tuner`. This creates a small temporary project and four builds. It keeps its directory for inspection. Its purpose is to check the CLI and result format. A tiny synthetic program may show no improvement.

## Verify typed JSON packaging

Run `cargo run --locked --manifest-path scripts/Cargo.toml -- check-typed-json` to compare the bundled parser sources with a freshly patched serde_json 1.0.157 archive and run the [parser checks](TYPED-JSON.md). Check `cargo tree --locked --no-default-features -e normal` for a default build free of both parsers. Run `cargo run --locked --manifest-path scripts/Cargo.toml -- package-source` to build and test `target/package/zuse-source.tar.gz` in a fresh directory. The unpublished parser is a local dependency, so use the Git checkout or this source bundle. The root `.crate` alone loses that dependency path during Cargo packaging.

## Reproduce the library comparisons

```sh
mkdir -p target/lab
rustc --edition 2021 -O scripts/pages.rs -o target/lab/pages
rustc --edition 2021 -O scripts/offset.rs -o target/lab/offset
target/lab/pages 33437
target/lab/pages 71983
target/lab/offset 33437
target/lab/offset 71983
```

Each output row ends with baseline nanoseconds, candidate nanoseconds and their ratio. The page harness checks stable indices. The rank harness uses select_nth_unstable on a copy for a single rank and sort_unstable on a copy for multiple ranks. It checks every result against independently sorted values. [Read the baseline notes](BASELINES.md). Run on idle hardware with release settings. Processor, toolchain and data distribution affect results.

## Dependency patches

Work on a disposable copy of the exact dependency. Read its license and local instructions. Check the base files against [the input hashes](bases.tsv) when present. For each patch in the component's specified order, run `git apply --check /absolute/path/to/change.patch` and then `git apply /absolute/path/to/change.patch` in the disposable checkout. Stop if the check fails. Do not strip line endings, force application or chain alternatives. Install any generated data listed in the module guide. Rebuild and run the original tests, differential tests and an independent workload before considering use.

## Interpreting the data

The [build profile study](../zuse-toolkit/zbuild/) uses two groups of 12 independent binaries, each built with four Cargo profiles. Each profile ran eight times per input. Order rotated within pairs, and timing used elapsed time on one pinned logical CPU. Other jobs ran on separate cores. Two inputs were used. For the main input each checksum matched a frozen reference. For the training input each checksum matched the ordinary release build. Rayon used its single-worker reference. The raw measurements and aggregates are included. The frozen evaluation harness and source corpora remain in the private lab.

Compare latency with latency, throughput with throughput and RSS with RSS. Larger application numbers come from separate experiments. Do not add the speedups or extrapolate one microbenchmark to the whole application.

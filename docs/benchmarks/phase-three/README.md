# Byte sorting, UTF-8 validation, decimal output and search

Four experimental Rust implementations combine techniques found in earlier crate screens. Each exposes one narrow operation under [the optional phase3 feature](../../USAGE.md#experimental-batch-operations). The [routing layer](../../ROUTING.md) uses these measurements to prioritize comparisons and selects implementations after local calibration. All four have losing workloads.

## What held up

Each range spans the three recorded runs on one ARM64 Mac with Rust 1.100.1. The comparison uses the fastest eligible control measured for that input in that run. A value below 1 means Zuse took longer.

| Operation | Input | Paired speedup | Fastest control | What limits it |
|---|---|---:|---|---|
| [Sort bytes](sort/) | 83-byte rows with runs of 11 equal bytes | **3.30–3.48×** | voracious_radix_sort 2.1.12 | Synthetic. With 277-byte rows and runs of nine it fell to 0.69–0.71×. Twelve-byte random rows reached only 0.23–0.24× against blazing-radix. |
| [Sort bytes](sort/) | 197-byte rows with runs of 19 | **3.20–3.40×** | blazing-radix 0.1.0 | Above 16 runs the compression attempt can add overhead. Uniform random 4 KiB rows were 0.91–0.92× against voracious_radix_sort. |
| [Validate UTF-8](utf8/) | Printable ASCII fields of 8–32 bytes | **1.92–2.01×** | smoothutf8 0.2.3 | Multilingual fields at those lengths reached 0.88–0.94×. Boolean result only. Already valid Rust strings need no validation. |
| [Search literal sets](search/) | 16 patterns on the forward and reverse timing traces | **1.18–1.20×** | daachorse 5.1.0 | Reused dictionary, first hit only. Excludes setup and up to 64 KiB of table storage plus entries. The collision case was near parity with Aho-Corasick. |
| [Append decimal lines](decimal/) | Small round IDs from the timing traces | **1.255–1.258×** | itoap 1.0.1 | Requires LF and a reused String. The time column reached 0.91–0.93× and full-width u32 values 0.77–0.78×. |

The [complete results](results.csv) include every loss and the control selected in each run. A total of 33 of 92 cases met both screening criteria in each of three runs, at least 1.03× median paired speedup and at least 75% strict wins. Seven were sort cases, seven search, sixteen validation and three formatting. Related input sizes and both trace orders count separately. This is a workload screen on one machine. It cannot predict whole-program performance or establish a universal fastest crate.

## Inputs and sources

The [fixtures](fixtures/) contain the inputs used to reproduce the decimal and search profiles. Decimal rows preserve the original round number and elapsed nanoseconds in file order. Search rows preserve the full text of the order, text and radix traces in that sequence. Both directions are included. The UTF-8 checks share path lists with the dashboard example.

The [source inventory](sources.csv) identifies the packages screened. Each comparison uses the versions in its own Cargo.lock.

## Reproduce

Run the following from this directory. The report reads the checked-in raw observations. The Rust runner builds the four isolated projects and writes new measurements to a fresh directory.

```sh
cargo run --quiet --locked --manifest-path ../../../tools/Cargo.toml -- suite phase-three | cmp - results.csv
mkdir -p target
rustc --edition 2024 rerun.rs -o target/rerun && target/rerun
```

Each harness checks output against a reference before recording results or checks every timed batch afterward. It varies method order and reuses storage where described. For each case and seed, select the independent control with the lowest median elapsed time. Divide its elapsed time by the candidate time in each matched round and take the median of those ratios. Count a win only when the candidate used less time. The diagnostic raw pair index is excluded. The UTF-8 control set includes the same fallback without the short ASCII path. The timing programs compile the candidate files directly, so application inlining, dependency features and allocation costs can change the outcome.

The confirmation seeds were 6178739 for sort, 527 for UTF-8, 76201 for search and 46227 for decimal. The confirmation used a separate build tree. Synthetic seeds vary generated data. The path lists and timing traces come from existing files and repeat. Test independent application inputs, malformed data and cold setup before deployment.

## Full rerun

A [second pass](repeat/results.csv) ran the same three seeds with [the Rust runner](rerun.rs). **32 of 92** cases met both criteria on all six measurements. The 16-byte fixed ASCII case fell to 14 wins in 20 rounds once. Treat this as a repeatability check on the same data. Across both passes the 83-byte clustered sort measured 3.30–3.48×, variable ASCII 1.89–2.01×, 16-pattern trace search 1.18–1.20× and round ID formatting 1.249–1.258×. Recompute the second pass with `cargo run --quiet --locked --manifest-path ../../../tools/Cargo.toml -- suite phase-three "$PWD/repeat" | cmp - repeat/results.csv`.

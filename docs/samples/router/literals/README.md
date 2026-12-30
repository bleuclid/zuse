# Fixed path checks and separator semantics

Local aarch64-apple-darwin Rust 1.100.1, Cargo release defaults. Set ZUSE_ROOT to a Zuse checkout. Reproduce from this directory with

```sh
export ZUSE_ROOT="../../../.."
D="$ZUSE_ROOT/docs/samples/router/globs"
cargo build --locked --release -j1
target/release/hunt-glob "$D" > fresh1.csv 2> fresh1.log
target/release/hunt-glob "$D" > fresh2.csv 2> fresh2.log
cargo run --quiet --locked --manifest-path ../../../../scripts/Cargo.toml -- router literals fresh1.csv fresh2.csv
cargo fetch --locked --manifest-path "$D/Cargo.toml"
rustc --edition 2024 run_control.rs -o target/run_control
target/run_control target/fresh-control
cargo run --quiet --locked --manifest-path ../../../../scripts/Cargo.toml -- router direct target/fresh-control1.csv target/fresh-control2.csv
```

Raw results in first.csv and second.csv plus corresponding logs. Run the literals command above with `first.csv second.csv`. For comparisons against the zglob patch, use the direct command with `control1.csv control2.csv`. The control runner refuses to overwrite existing output files. Choose a new prefix for each run. It checks the cached glob 0.3.4 archive, extracts it to a fresh temporary directory, applies the two release patches and builds a separate binary.

Inputs are 400 repository paths and 91 held-out crate paths and shared rules from the published cycle 18 harness. Every path's ordered match IDs checked first. Zero-hit cases omitted. Precompiled globset 0.4.22 checks a single rule via is_match, multiple via matches_into. fast-glob 1.1.2 validates once and interprets each pattern via glob_match. Direct code uses one fixed predicate per case. All implementations reuse an ID vector, black-box the path and result, exclude disk, compilation, and rule setup, and time a batch of full passes. One warm-up and 20 alternating pairs per case and run. Times in ns, order 0 globset, 1 fast-glob, 2 direct. Ratios are medians of baseline ns divided by candidate ns. Separate binaries and batches for the two baselines. CPU unpinned and caches warm.

In default mode globset allows a wildcard to span slashes. fast-glob disagreed with the default 32-rule IDs for 358/400 and 87/91 paths. Literal mode sets globset literal_separator(true) and therefore changes the question. ID equality then passed on every fixture. fast-glob achieved 0.212–0.380× globset on 8 rules and 0.075–0.128× on 32. Single-rule wins in that mode had only 5 positive paths and none held out. No general replacement is warranted.

Direct default-mode checks won all 200 paired measurements against each baseline. The fixed suffix *.rs using ends_with reached 14.67–15.56× vs globset and 2.40–2.90× vs patched glob. The fixed prefix src/* using starts_with reached 28.81–29.25× and 5.45×, but only 6/400 paths matched and the zero-hit held-out case was omitted. The substring *src/* using contains reached 9.48–11.66× and 13.50–18.28×. Only use these shortcuts for fixed, case-sensitive strings with equivalent separator semantics. No general syntax, dynamic pattern selection, directory traversal, Windows, non-UTF8, or end-to-end claim.

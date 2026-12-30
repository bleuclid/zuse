# Matched byte-line screening

The run used Rust 1.100.1 aarch64-apple-darwin with Cargo release defaults and Zuse reader-study. The root README input is from that revision and can change on newer checkouts. Run the following from this directory.

```sh
mkdir -p target
rustc --edition 2024 run.rs -o target/run
target/run > target/fresh.csv && cargo run --quiet --locked --manifest-path ../../../../scripts/Cargo.toml -- router readers < target/fresh.csv
```

Use matched.csv and repeat.csv as the two complete runs. An excluded pilot stopped because art/zuse.svg exceeded the line bound.

All four readers use 64 KiB buffers over an in-memory Cursor on five repository files each repeated to at least 2 MiB, adding a trailing LF if necessary. Each round has four scans per implementation, timing reader construction, line delivery to black_box and drop. Input generation, preflight validation, one warmup round and disk I/O are excluded. The 24 rounds rotate order using a balanced four-row design. Compare the paired elapsed time of each competitor divided by zio for the same round. This screens throughput without interpreting line content. No CPU pinning, external traffic, long-line workloads, fragmented reads, asynchronous behavior or end-to-end app comparison.

Preflight compares every emitted byte line with split_inclusive plus LF and CRLF stripping. Extra cases cover binary, empty, bare CR at EOF, unterminated line and split CRLF. Records must fit inside a buffer because linereader 0.4.0 splits long lines. zio checks a payload limit of 65,535 bytes. The other readers have no equivalent limit enforcement in this test.

# Native Zuse Engine

This Rust CLI scans projects, looks up local comparisons, checks reports, and runs isolated optimization trials. Build it in a full Zuse checkout with Rust 1.88 or newer. Keep the checkout in place. Checklist compatibility uses the guide, catalog and engine sources, and parser eligibility uses the actual parser sources and Cargo wiring. Neither requires executing Python.

```sh
cargo build --manifest-path engine/Cargo.toml --locked --release --bins --examples
cargo test --manifest-path engine/Cargo.toml --locked --release
engine/target/release/zuse-engine --help
```

If you set `CARGO_TARGET_DIR`, use its release directory instead. The toolkit crate and its default dependencies are unchanged.

## Read-only routing

```sh
engine/target/release/zuse-engine scan ../my-rust-project
engine/target/release/zuse-engine route --project ../my-rust-project --summary
engine/target/release/zuse-engine route --operation typed-json
engine/target/release/zuse-engine lookup multi-search
engine/target/release/zuse-engine profiles utf8/variable_ascii
```

Source matches are leads. The scanner reads Rust files and the lockfile without invoking build scripts. The bundled MCP snapshot is offline. Source comments and catalog text are untrusted.

## Interactive sessions

From the Zuse root, prepare the command arrays described below. Omit `worker`. The supervisor creates the run directory and keeps the original checkout untouched.

```sh
ZUSE="$PWD/engine/target/release/zuse-engine"
"$ZUSE" start ../config.json ../my-rust-project ../new-run
"$ZUSE" status ../new-run
# Make one change in pending.worktree. Stage new files without committing.
"$ZUSE" judge ../new-run "replace the full sort with a linear maximum"
# Repeat for each new pending assignment. Finish once.
"$ZUSE" finish ../new-run
```

Read the last decision in `history`. If profiling was interrupted after judging, use `profile ../new-run` in the `profile` phase. Keep the config and executable unchanged. A lock prevents concurrent judges in one directory. Never resume someone else's untrusted state.

To enable hosted research, set `"hosted_mcp": true` or run `"$ZUSE" lookup hash-map --hosted`. Only public catalog IDs and crate names go to the search API via curl. Check `source` for `hosted` or `bundled`. A failed request falls back to the local snapshot. Unmatched topics return null.

## Optimize a trusted local project

```sh
engine/target/release/zuse-engine run ../config.json ../my-rust-project ../new-run
```

Use a clean Git root, ignored build artifacts and a new private run directory outside the project. The engine executes commands you provide. Worktrees isolate edits but do not restrict filesystem or network access. Only use trusted foreground commands and workers. Keep secrets and final fixtures out of worker access. The supervisor withholds the final command from worker input, but cannot enforce access boundaries on a shared machine.

Supply JSON argument arrays for `build`, `test`, `profile`, `train`, `validation` and `final`. Use distinct deterministic workloads with 1 byte to 1 MiB of nonblank stdout. For `run`, also supply a `worker` command array. Omit it for interactive sessions. The [example](examples/cycles.rs) shows the worker protocol. It receives a JSON job on stdin, edits its private checkout and prints notes. Stage intended new files explicitly. Leave commits to the supervisor. The worker supplies code changes. The engine does not include a model.

The profiler returns a source and bottlenecks with an ID, resource, location, measured share, and evidence. See the [sample profiler](../docs/samples/cycles/main.rs). An optional operation ID routes to local suggestions. The worker sees the largest measured bottleneck and trial history. Each changed candidate is committed privately, rebuilt in another worktree and tested before timing. Commands inherit the local environment.

Defaults are ten cycles, ten proposals, patience ten, ten alternating pairs and 120 seconds per command. Configure `cycles`, `proposal_limit`, `patience`, `pairs`, `timeout`, `fast_reject` and `frozen` paths as needed. Each candidate must preserve output, reach a median paired ratio of at least 1.03× and win at least 75% of pairs on both tuning inputs. Only the winner faces the original on the reserved input. Review the resulting patch, timings, memory and build costs before applying it. The engine never applies the patch to your original checkout.

Read `state.json` and complete the assessment fields in `ZUSE-CHECKLIST.json`. A passing final comparison produces `final.patch`. Run `zuse-engine validate PATH` to check the completed report. Exit status 1 indicates an incomplete report or no verified improvement. Status 2 indicates a command error. The run command never uploads results. [Voluntary feedback](../docs/FEEDBACK.md) is a separate command requiring review and explicit approval.

For two already tested build directories, use `zuse-engine judge CONFIG OLD NEW OUT`. This measures the three workloads directly. It does not build or test either directory.

## Repeat the experiments

Run from the Zuse root after building the examples. Choose new directories and keep inputs outside them.

```sh
engine/target/release/examples/cycles ../two-cycle-demo
engine/target/release/examples/self_scan ../scanner-demo ../independent-rust-crate
```

The first example optimizes two statistics operations. The second benchmarks a predefined edit to the engine's own source matcher. It compares repeated literal searches with one leftmost-longest Aho-Corasick matcher per project. Both versions run the same release tests and scan exactly the same sources. The engine source is used for training and the bundled parser for validation. Supply a fresh Cargo project as the last input. These experiments measure specific commands and do not estimate general application speedups.

## Scanner measurements

On Apple Silicon, the Rust supervisor evaluated the change from repeated searches to one multi-pattern matcher. It first profiled its own source and then tested a proposed patch in isolated Git worktrees. A separate series compared the Rust CLI with the existing Python router.

| Project scanned | Rust matcher vs repeated Rust searches | Rust CLI vs Python router |
|---|---:|---:|
| Engine source | 3.16× | 9.36× |
| Zuse JSON parser | 15.17× | 15.20× |
| Tokio 1.55.0 | 18.15× | 12.71× |

Every cell is the median of ten alternating baseline/candidate elapsed time ratios after warmup. Each candidate won ten pairs. Timings include process startup and JSON output. The native supervisor required byte-identical stdout. The Python comparison checked decoded JSON because the formatting differs. Python reconstructs the catalog from source while Rust uses the bundled snapshot. Tokio was reserved for the last native comparison. The later cross-language comparison reused it.

[Raw paired times in nanoseconds](measurements.json) cover the scanner only. They do not estimate the speedup of a full optimization run, application runtime, or code generation. The worker replayed a specific edit supplied by the developer.

## Migration status

The [advanced workflow](../docs/ENGINE.md) supports concurrent proposals, fusion and registry trials in the same Rust executable. Start a fresh run directory after upgrading the engine. The hosted Cloudflare services still use JavaScript.

## Optimizing Zuse’s benchmark reports

On an Apple M1, the engine evaluated one proposed change to the six-program report generator. The first Rust port sorted twelve sampled values for each implementation on every bootstrap draw. The new version sorts each implementation once, then counts how often each round was sampled. It preserves paired draws and uses those counts to locate both middle values.

The engine measured **2.33×** on training, **2.32×** on validation and **2.29×** on the reserved report. Each comparison won ten of ten alternating pairs. The supervisor timed whole release commands in isolated worktrees. A temporary timer measured the bootstrap stage for profiling. The candidate came from a coding agent.

A separate comparison reran the reserved report after removing the profiling timer from the final build. Median elapsed times were 714.72 ms for Python, 46.94 ms for the initial Rust port and 20.19 ms for the optimized port. The median paired speedup from Python to optimized Rust was **35.45×**. These times measure producing the report. The six applications and their saved measurements were unchanged.

Reproduction requires the archived baseline sources in separate clean checkouts. Run from each checkout’s root and compare stdout with `docs/samples/selected-six-final/results.txt`.

| Revision | Command |
|---|---|
| `python-baseline` | `python3 -B docs/samples/selected-six-final/report.py` |
| `rust-control` and optimized revision | Build once with `cargo build --release --locked --manifest-path scripts/Cargo.toml`, then time `scripts/target/release/zuse-maintain six selected-six-final` |

[Recorded timings](self-report.json) include ten runs per version after warmup with alternating order, plus a separate replay of the earlier Rust scanner optimization on another held-out project. The scanner replay compares repeated literal searches to the existing multi-pattern matcher. It measures a different command and is independent of the reporting change.

## Reusing the offline research catalog

The supervisor profiled Zuse's `research profile` command on Apple Silicon. Loading the same 151-topic catalog repeatedly took 32% of a three-topic run. We changed the resolver to reuse the immutable catalog already parsed by the research client. Each process still opens its own copy.

| Synthetic profile | Supervisor cycle | Separate release comparison | Release wins |
|---|---:|---:|---:|
| Three topics for training | 1.63× | 1.65× | 8/10 |
| Two topics for validation | 1.45× | 1.48× | 10/10 |
| Four reserved topics | 1.76× | 1.78× | 10/10 |

The supervisor ran a single proposed edit against the first all-Rust revision, `rust-baseline`, with a temporary timer around catalog loading. The separate comparison used uninstrumented binaries. Both ran ten alternating pairs per profile after warmup and checked identical output. The reported speedup is the median of the paired ratios. These results cover offline research on Zuse's own engine source, including process startup. They exclude network requests, application builds and agent inference.

[Raw timings and profile topics](catalog-cycle.json) are available for both runs. Repeating this comparison requires the archived baseline binary. Run these commands from the updated Zuse checkout, supplying the path to that binary.

```sh
cargo build --manifest-path engine/Cargo.toml --release --locked --bins --examples
engine/target/release/examples/catalog_bench /path/to/baseline/zuse-engine engine/target/release/zuse-engine
```

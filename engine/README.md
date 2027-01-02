# Zuse Engine

Zuse Engine profiles a Rust application, tests each proposed change in isolation and keeps the fastest verified build. Your coding agent writes the changes.

**Optimizing a project?** [Connect Zuse MCP and paste the prompt](../README.md#optimize-your-rust-project). The commands below are for running the engine yourself.

## Build the CLI

Use Rust 1.88 or newer and a full checkout. Keep it available throughout the run. The engine checks the guide, catalog and sources when validating checklists and verifying the typed JSON parser.

```sh
cargo build --manifest-path engine/Cargo.toml --locked --release --bins --examples
cargo test --manifest-path engine/Cargo.toml --locked --release
engine/target/release/zuse-engine --help
```

If you set `CARGO_TARGET_DIR`, use its release directory instead.

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../docs/art/workflow-tree-motion.svg?v=grid">
  <img src="../docs/art/workflow-tree.svg?v=grid" width="100%" height="365" alt="Zuse Engine profiles the application, consults MCP and Zuse Research, benchmarks candidates against the fastest verified build, then profiles again.">
</picture>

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

To enable hosted research, set `"hosted_mcp": true` or run `"$ZUSE" lookup hash-map --hosted`. Only public catalog IDs and crate names go to the [Zuse MCP server](../mcp/#connect-an-mcp-client) via curl. Check `source` for `hosted` or `bundled`. The CLI falls back to the bundled snapshot if the request fails. In an [agent run](../OPTIMIZE.md#verify-zuse-mcp-first), ask before continuing offline. Unmatched topics return null.

## Optimize a trusted local project

```sh
engine/target/release/zuse-engine run ../config.json ../my-rust-project ../new-run
```

Use a clean Git root, ignored build artifacts and a new private run directory outside the project. The engine executes commands you provide. Worktrees isolate edits but do not restrict filesystem or network access. Only use trusted foreground commands and workers. Keep secrets and final fixtures out of worker access. The supervisor withholds the final command from worker input, but cannot enforce access boundaries on a shared machine.

Supply JSON argument arrays for `build`, `test`, `profile`, `train`, `validation` and `final`. Use distinct deterministic workloads with 1 byte to 1 MiB of nonblank stdout. For `run`, also supply a `worker` command array. Omit it for interactive sessions. The [example](examples/cycles.rs) shows the worker protocol. It receives a JSON job on stdin, edits its private checkout and prints notes. Stage intended new files explicitly. Leave commits to the supervisor. The worker supplies code changes. The engine does not include a model.

The profiler returns a source and bottlenecks with an ID, resource, location, measured share, and evidence. See the [sample profiler](../docs/benchmarks/cycles/main.rs). An optional operation ID routes to local suggestions. The worker sees the largest measured bottleneck and trial history. Each changed candidate is committed privately, rebuilt in another worktree and tested before timing. Commands inherit the local environment.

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

# Zuse Engine guide

Start with one real workload. The supervisor chooses the next change based on the measured bottleneck. The judge compares that change with the fastest verified build. The next round profiles whichever build won.

For the default workflow, use the [agent instructions](../OPTIMIZE.md). This guide covers manual configuration, worker adapters and automated runs.

## Zuse Engine

The [Rust CLI](../engine/README.md) supports local source scans, checklist generation and validation, interactive trials, hosted catalog searches and paired comparisons. The advanced Rust workflow below adds multi-worker planning, fusion and automatic registry trials. Use a separate run directory for each supervisor.

For the one-prompt workflow the coding agent supplies the edits. It can use the built-in supervisor with the following settings in the workload config. Keep the project-specific build, profile, test and input commands described below.

```json
{"supervisor":"builtin","planner":"zuse-engine","agents":1,"cycles":10,"proposal_limit":10,"patience":10,"serial_cycles":0}
```

The agent can implement assignments itself with the manual loop. The `auto` command requires a trusted worker. The chat connector and command-line engine have separate network access. The agent can use [one Zuse connection](../mcp/#connect-an-mcp-client) to look up candidates and optionally submit reviewed feedback. Set `"hosted_mcp": true` only when the terminal can also reach Zuse MCP. The CLI otherwise uses its bundled catalog or a configured local server. If only the chat connection works, use its candidates for manual Cargo trials. The hosted resolver checks the exact candidate named in the bundled catalog. The full local resolver can also search beyond it.

Zuse Engine supplies `research_candidates` in each assignment when the project has a Rust source tree. These are possible matches from source patterns. Check the cited location and the measured cost before spending a proposal. A catalog match alone does not justify adding a dependency.

For a compatible hot operation, point the project's Cargo dependency at the local Zuse checkout and enable only the feature named in the candidate. An empty feature field uses the default API. Use a path valid in the actual project and its isolated build worktrees. Keep the checkout available for future builds if it remains a path dependency. For example, a stable ascending integer-key sort on compact Copy records can try `zuse::sort::copy_by_u64(&mut rows, |r| r.key)` without optional features. Preserve signed ordering and tie semantics.

When a winning change includes several edits, benchmark the same implementation with only the Zuse Research call replaced by its standard Rust or upstream equivalent. Check outputs and repeat on another input. Record the API, baseline, measurements and decision in the worker notes. Drop the dependency if its benefit does not repeat. Reserve no fixed number of rounds for library trials.

For a staged ten-round search, set `"serial_cycles": 5`, `"cycles": 10`, `"patience": 10`, `"agents": 1` and `"proposal_limit": 10`. Cycles 1–5 focus on reducing serial work. Starting at cycle 6, workers may add safe parallelism when the whole workload benefits. Keep the same timing and correctness requirements. Omit `serial_cycles` for unrestricted Zuse Engine.

This experimental policy applies to the measured application. Independent projects may still run concurrently. Use it for an initially serial workload. Workers must check dependencies for implicit parallelism. The judge screens additions for common Rust threading calls and crates. Static screening can miss indirect calls or flag comments and does not constrain operating-system threads. Verify actual thread counts separately when required.

Zuse Engine is the default planner for new runs. Use `"supervisor": "builtin"` with a trusted worker. For a ten-proposal trajectory use `"agents": 1`, `"cycles": 10`, `"proposal_limit": 10` and `"patience": 10`. Parallelize independent projects. Each assignment counts once, including blocked and failed work. The status output includes the planner, assigned count and remaining proposals. Pending assignments reserve a slot. The limit does not meter tokens or calls made inside an adapter.

Start with the measured leader and look for work to eliminate across the application. A fully evaluated near miss within 10% on both inputs can be extended twice while the verified champion remains the timing control. For source research, configure local MCP and enable source reading where permitted. Cargo changes must follow project policy. Use automatic registry trials only when authorized. Additional workers can test alternatives in parallel against the same winner. Set `"planner": "portfolio"` for the previous strategy. Existing run directories retain their planner.

## Parallel search

Set `"supervisor": "builtin"`, `"fusion": true` and `"agents": 3` with a trusted worker adapter. Use [local MCP and registry trials](#automatic-crate-trials) where permitted. The planner ranks proposed work by measured cost and discounts additional trials on the same hotspot. When cycles and patience both exceed one, it opens with one algorithm proposal so that subsequent workers can challenge a concrete solution. With a single cycle or patience of one it branches immediately. Other workers test native Rust, package alternatives and complementary edits. Workers edit isolated copies of the same champion. The judge tests proposals serially and the engine profiles the selected revision again.

After a stall, one worker per hotspot can continue a correct near miss within 10% of the champion on both datasets, for up to two levels. The champion remains the performance control. Other workers start from the verified revision.

On subsequent cycles the integrator can reuse up to two complementary trials for the current hotspot. It gets their IDs, timings and bounded Rust excerpts from local patches. It must implement a new candidate on the champion. All normal tests, timing gates and final verification still apply. Review what your worker adapter can receive before enabling this option. Without eligible source evidence, workers continue local optimization. Omit fusion for the default Zuse Engine path.

## Deployment check

Use this optional check on trusted, deterministic, read-only release CLIs with absolute input paths and stable nonempty stdout. Independently test each binary first. All launches use the binary's parent directory. Use equivalent runtime assets. Keep the deployment CPU and memory limits fixed. Do not run a binary that mutates data, contacts services or needs secrets.

Use `"$ZUSE_RESEARCH/engine/target/release/zuse-engine" planning guided deployment.json`. A minimal configuration looks like this.

```json
{
  "binary": "/path/to/verified-app",
  "profiled_binary": "/path/to/pgo-app",
  "rayon": true,
  "train": ["run", "/data/train"],
  "scale": ["run", "/data/scale"],
  "validation": ["run", "/data/validation"],
  "final": ["run", "/data/unseen"]
}
```

Omit the optional profiled binary if unavailable. To prepare one for a Cargo binary, keep the original executable separate, then use `cargo rustc --release --locked --bin APP -- -Cprofile-generate=/absolute/new-directory` with the same project settings. Run only train and scale. Merge those raw profiles using the matching LLVM toolchain with `llvm-profdata merge -o /absolute/profile.profdata /absolute/new-directory` and rebuild using `-Cprofile-use=/absolute/profile.profdata` in place of the generation option. This instruments the application crate. Keep profiles private. Verify correctness and build costs and repeat after significant changes.

Set rayon only if the program uses Rayon's configurable global pool. The deployment check compares the inherited setting and 1, 2, 4 and 6 workers. It compares the top two eligible candidates on both training and validation and checks one finalist on an untouched input. Use the reported recommendation. A suffix such as `-4` means `RAYON_NUM_THREADS=4` for this deployment only. No files or global settings are changed by the selector. Include peak memory, binary size and additional build cost before recommending a change.

## Start

Use Rust 1.88+, Git, a trusted, committed project root, and a new private state directory outside the project. Use an explicit snapshot if there are pending edits. Never stash or commit user changes without permission. Keep benchmark fixtures, profiler adapters, tests and final inputs outside candidate worktrees. Only run trusted commands. Git worktrees isolate edits but provide no security boundary.

Run from the project with `ZUSE_RESEARCH` set to the full Zuse checkout. The Rust command and `cargo zuse optimize` with the tuner installed use the same engine.

```sh
ZUSE="$ZUSE_RESEARCH/engine/target/release/zuse-engine"
"$ZUSE" start ../workload.json . ../run-01
```

Adapt this example to the actual release binary. Every command is an argument array executed in the respective worktree. Cargo builds use its local target directory. Use absolute paths for external adapters and input files.

```json
{
  "test": ["cargo", "test", "--locked", "--release"],
  "build": ["cargo", "build", "--locked", "--release"],
  "profile": ["./target/release/app", "--profile", "train"],
  "train": ["./target/release/app", "train"],
  "validation": ["./target/release/app", "validation"],
  "final": ["./target/release/app", "unseen"],
  "planner": "zuse-engine", "cycles": 10, "agents": 1, "proposal_limit": 10,
  "patience": 10, "pairs": 10, "timeout": 120
}
```

The judge rejects edits under root `tests/` and `benches/`. Add `"frozen": ["src/profile.rs"]` to protect other files and directories. Keep independent checks outside the project even when using frozen paths.

The project-specific profile command must return JSON on stdout. Use sampling, tracing or instrumented stage measurements of the **current build**. The engine checks structure and records the source. The supervisor must review whether the evidence is representative. Use comparable shares of the same objective. Avoid overlapping parent and child samples. Include other counters, memory, waiting, tail latency and build costs in evidence when available. Do not invent percentages for unavailable counters.

```json
{
  "source": "exclusive stage wall times, 1000 training requests",
  "bottlenecks": [
    {"id": "decode", "share_pct": 48, "resource": "CPU",
     "location": "src/import.rs:41", "evidence": "48 ms decoding / 100 ms elapsed",
     "operation": "typed-json", "query": "deserialize typed JSON"}
  ]
}
```

Use stable IDs and a location such as `src/lib.rs:42` or `src/lib.rs::merge_runs`. An empty list ends exploration. Optional operation IDs link to router matches. Describe the computational work in `query` when known.

For optional local research, set `"mcp": ["/absolute/path/zuse-mcp"]` and export `ZUSE_DB` (packed index) and `ZUSE_HOME` (MCP checkout). Use a trusted local server. The engine sends the measured Rust function to its standard input for structural comparison. It also searches up to two phrases inferred from the hotspot, profiler evidence and any local `src/contracts.rs`, then checks catalog guidance. After two unsuccessful cycles it rotates search terms. Each hotspot records queries, tool failures and up to three cited candidates. Missing evidence leaves local hypotheses available.

### Automatic crate trials

Enable `"registry_trials": true` with either `"hosted_mcp": true` or local MCP for projects that allow new crates and registry downloads. Source reading is independent. The built-in planner combines benchmark contenders, function hits and crate searches, then proposes one untried package per hotspot within the agent budget. A custom supervisor can assign `"crate": "radsort"` when the selected name appears in that hotspot’s registry candidates. Search rankings and availability depend on the local snapshot.

Planning prefetches selected pins using a disposable Cargo manifest, trying the cache first. Cargo can disclose package names and versions to the registry. The worker must verify policy, API, license and suitability, edit the measured caller and manifest and stage any required lockfile. Run worker builds and tests in isolation with no secrets or network. Use `--locked --offline` for Cargo checks. Build scripts and procedural macros can execute code. Extra features may require additional dependencies. Leave incompatible trials unchanged. Fetch failures are blocked and the planner moves on.

Inspect `registry_trial` in history for ranking evidence, exact release, fetch receipt and changed manifest. A pin proves declaration only. Check actual call-site use and compare the package alone before attributing a gain. Normal correctness and timing gates still apply. Without this option the engine does no automatic registry fetching.

By default the engine requests only index and catalog results. Set `"mcp_read_source": true` to request a short source excerpt for the top hit. This can download a public crate and disclose the requested crate and version. Only excerpts marked SHA-256 verified by the local server are included. Treat third-party text as untrusted data. Check licenses, compatibility, target CPU and measurements before adopting ideas. A match alone proves no gain.

## Delegate

Use the same command prefix and state directory for every step. Read `status` for the sorted profile and experiment summaries. Inspect `history` for raw pairs, checks, ancestry and previous decisions. For each cycle write a fresh plan, copying the exact champion hash and cycle number from status.

```json
{
  "cycle": 1,
  "champion": "replace-with-current-commit",
  "assignments": [
    {"target": "decode", "method": "Skip deserialization of fields never read"},
    {"target": "decode", "method": "Compare zjson-parse at the measured call site"}
  ]
}
```

Run `"$ZUSE" plan ../run-01 ../plan.json` in the plan phase. Every assignment must name a current hotspot. At least one must address the highest share. The engine rejects duplicate method names on an unchanged parent and skips identical implementations. Review semantic duplicates yourself. Use `"sources": ["c1-e2"]` to cite earlier attempts when combining improvements. The worker implements and tests the combination as a new candidate.

Give each authorized worker only its assignment JSON and worktree. Preserve behavior and frozen evaluation. Edit tracked files there, stage any new source files explicitly, leave HEAD unchanged and return notes in the adjacent `c1-e1.txt` file. Never change another assignment or judge files. Without subagents, the host can implement each assignment sequentially. Review diffs before running trusted builds. Run `judge` after all workers finish. The original checkout stays untouched.

Optional automation uses trusted commands supplied by the host. Add `supervisor` and `worker` argument arrays to the config and use `"$ZUSE" run ../workload.json . ../run-01` for a new run or `"$ZUSE" auto ../run-01` to resume. The supervisor receives status JSON on stdin in the run directory and emits one plan or `{"stop":"reason"}`. Workers receive their brief on stdin in isolated worktrees and return notes on stdout. `delegate` runs just the worker stage. The engine includes no model provider or credentials. Only enable automatic execution in a controlled environment with authorized workers. Keep the holdout inaccessible to them.

## Judge and finish

Time deterministic, finite, side-effect-free batch commands. Include enough work to dominate process startup. Each must print the same nonempty result or canonical digest as the baseline, at most 1 MiB. Exit nonzero on failed checks. The timeout is in seconds per command.

The runtime judge warms both builds and alternates order. It requires at least 1.03× median paired speedup and 75% wins on each input against both parent and original. The best minimum parent speedup wins. Validation is reused for selection. After the cycle budget or patience limit, or when stopping early at a plan boundary, run `finish`. It seals the experiment before testing the champion against the original on the third workload. Distinct commands cannot prove distinct inputs. If the sealed run fails, investigate and reserve new data before retrying.

The engine updates `cycle_evidence` in the private checklist after each judgment. It preserves your annotations. The evidence includes decisions, measurements and the final comparison. Review it for private data before sharing. Only a passing finalist earns `final.patch`. Review resource costs, correctness and combined changes before applying it. The runtime judge does not certify memory, tail latency or clean builds. Follow [the reporting guide](../OPTIMIZE.md) and complete the generated checklist. Confirm the patch still applies to the original revision, apply only authorized changes and rerun tests. Keep private evidence and history outside disposable build caches. The run directory contains source history and raw command arguments. Never include credentials or publish it.

Resume using the same engine and state directory. Use `profile` to retry an interrupted profile. Inspect incomplete worker assignments before judging. Completed judgments persist between attempts. Never reuse a sealed holdout. The run lock prevents concurrent supervisors.

## Try two real cycles

From the Zuse root run `cargo build --release --locked --manifest-path engine/Cargo.toml --bins --examples && engine/target/release/examples/cycles ../zuse-demo` with a new directory. This [offline example](benchmarks/cycles/demo.rs) creates a tiny Git project, measures two statistics stages and uses scripted workers to replace full sorting for the most expensive stage first. Check `../zuse-demo/run/state.json` for the observed order, raw pairs and final decision. The measurements include startup and input generation. The example needs Git and Rust on macOS or Linux. It tests orchestration without contacting an AI provider. Timing and the number of accepted changes vary by machine.


## Measure time to a verified patch

Set `ZUSE_TIMING=1` on the engine command. Each stderr record has the form
`zuse-stage <name> <microseconds>`. Compare `total` across fresh runs with the
same project, commands, workers and pair count. Check the final verdict and
patch before comparing times. A failed run also emits timings.

- `total` covers one supervisor invocation from start or resume through return.
  For manual sessions, separately time gaps between commands and any outside agent work.
- `worker_batch` measures elapsed time across concurrent workers. Individual
  `worker` times can overlap. `supervisor` measures the external planner.
- `checks` includes `build`, `test` and the clean checkout check.
- `profile`, `train`, `validation` and `final` track profiling and paired comparisons.
  Setup, baseline probes, research and other orchestration also count toward the total.

The engine builds first, then runs tests in the same Cargo target directory.
Both must succeed before measurements begin.

## Early rejection

New runs default to `"fast_reject": false` so measured branches can be revisited.
With `"fast_reject": true`, after each balanced pair of comparisons,
the judge checks whether winning every remaining comparison could still meet
the 75% win requirement. If that is impossible, it stops. It also skips later
comparisons after any required comparison fails. A rejected trial may therefore
have only training data or no comparison with the original. Partial samples
carry `stopped_early` and `planned_pairs`. Their medians describe a partial run
and should never be advertised as a speedup.

Every promoted candidate still completes all required comparisons and the final
holdout always uses the full pair count. Set `"fast_reject": false` for complete
diagnostic traces, including rejected candidates. Existing runs without this
setting retain their original behavior.


## Compact Playbook (experimental)

Set `"compact_playbook": true` in a new run to give workers a measured handoff.
The supervisor builds it from judge records. Each assignment includes up to
eight recent trials on its target and accepted changes across targets. Entries
record the attempted method, decision, error and measured parent ratios with
win counts. The next worker is asked to challenge an assumption after a stall.
Explicitly cited source experiments remain available under `relevant`.

In auto mode, the supervisor receives the latest eight history rows and the
compact handoff. Use `history` to inspect the full record. The plan validator
still checks all previous methods on the same champion. This option changes
briefs only. MCP remains separately configured. The experimental retry used
in the multi-file study is excluded from the default judge.

## Benchmark-guided trials

Inspect `suggested_plan` in `status` or set `"supervisor": "builtin"` with a trusted worker command to use this plan during `auto`. The optional portfolio planner ranks trials by exclusive time share divided by one plus the number of assignments already proposed on the same target. It skips previously attempted methods on the current champion, prioritizes eligible exploratory continuations, and stops when the leading hotspot has no remaining strategies. A custom supervisor command still works. The worker implements edits. The local planner itself makes no external model calls.

Each profile includes a `portfolio` per bottleneck. Supply an explicit MCP operation ID when known. Otherwise the adviser ranks operation names from the measured function and query. The engine requests up to three local benchmark tables, keeps workload and platform metadata, suggests local APIs and rotates trial strategies with history. The `ceiling_at_2x` field estimates the application speedup if this hotspot alone becomes twice as fast, assuming exclusive time. Without MCP, the local strategies and API suggestions still work.

Use a trusted local server. With `mcp_read_source` enabled, the engine first looks for code in a measured crate, falling back to ordinary results. It can request up to three excerpts per hotspot and retains the first usable one. Downloads can disclose public crate names and versions. A matched crate can contain unrelated functions. Confirm API identity and compatibility. Neither an index result nor a timing on another CPU qualifies a build.

The supervisor can assign standard Rust, Cargo and Zuse implementations independently. The host worker edits the real manifest and stages intentional new lockfiles. Use locked release builds where appropriate. Ensure any local Zuse path resolves from isolated worktrees and replace temporary paths with durable approved dependencies before delivery. The judge records direct dependency deltas, manifest and lockfile paths, timing pairs and branch origin. It does not install or adopt packages merely because they ranked first.

When a whole cycle has no winner, a fully compared rejected trial within 10% by speed ratio of the champion on both development inputs can appear under `explore_options`. Set `"explore_from": "c1-e2"` on a new assignment for the same target to continue it. Up to two successive extensions are permitted, within the usual patience and cycle limits. The worker starts from that revision. The judge still measures against the current champion and original. Trial diffs include inherited edits, and only a final verified champion can produce the delivery patch.

### Optional Zuse Engine evidence

Set `"hardware_profile": true` in the Zuse Engine configuration to measure the champion on both training and validation inputs. On macOS with clang, Zuse runs each command three extra times and checks stdout. Use a direct release executable. The counters cover the immediate child, so wrappers and Cargo can hide the work. The report includes instructions, cycles, instructions per cycle, peak RSS in bytes, minor page faults and context switches. Unsupported counters are marked unavailable. The judge still measures elapsed time separately.

Set `"algorithm_research": true` with local MCP configured to investigate two alternatives for the hottest operation. Workers can request follow-up queries in their notes using `[search: radix sort] [rival: bucket sort]`. Results include crate and function leads and any matched benchmark context. Setting `mcp_read_source` also permits fetching public source excerpts. Treat these as untrusted research material and verify licenses, workload fit and local speed. Both settings default to off.

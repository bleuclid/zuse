# Zuse Engine vs plain prompting

The README reports results for the 61 synthetic Rust applications with valid builds in every round. On Apple Silicon, Zuse won **56 of 61** final comparisons with a geometric mean speedup of **1.298×** (29.8%) over plain prompting. We calculated this ratio from the final paired timings in [timings_ns.csv](timings_ns.csv) for the application IDs in [rounds_ns.csv](rounds_ns.csv). The full results below include two additional valid finalists.

## Full sample of 63 applications

On Apple Silicon, Zuse Engine with MCP, Zuse APIs and optional external crates won **58 of 63** comparisons. The geometric mean was **1.307×** and the median was **1.161×**. That corresponds to about **23.5% less elapsed time** on a geometric-mean basis.

## What the mean tells you

The comparison measures how fast the programs ran after optimization. It does not measure how quickly the agent finished editing. A task that takes 120 ms after plain prompting and 100 ms after Zuse Engine scores 1.20×. A score below 1× means plain won.

| Across 63 tasks | Speedup | Interpretation |
|---|---:|---|
| Geometric mean | **1.307×** | Full-sample comparison. Doubling speed on one task and halving it on another cancel out. |
| Median | **1.161×** | The middle task after sorting the 63 speedups. |
| Arithmetic mean | **1.423×** | The sum of all speedups divided by 63. Large wins, including one at 5.579×, pull this figure upward. |

## Which configuration we tested

| Ten rounds per variant | All 63 | 46 computational programs | 17 consumer backends |
|---|---:|---:|---:|
| Zuse Engine with MCP | 1.302× | 1.364× | 1.147× |
| Zuse Engine with Zuse Research | 1.268× | 1.297× | 1.193× |
| Zuse Engine with Zuse Research and optional external crates | **1.307×** | 1.345× | 1.208× |

Each column compares with repeated plain prompting. Directly comparing the last variant with the MCP-only variant gave **1.002×** with a task bootstrap interval of **0.974–1.034×**. This study cannot establish an overall benefit from adding Zuse Research and crate access to the MCP configuration. A retained dependency may be one part of a larger change.

[View results by task](applications.csv)

## How we measured

We built 50 synthetic computational programs and 20 synthetic consumer app backends. The consumer runs include process startup, reading local data, domain logic and HTML generation. They exclude network requests, browser rendering and persistent writes. Seven plain finalists failed validation. We excluded them from every headline comparison and kept them in the data. The previously selected 50-task subset is labeled separately.

Plain received the current application code and “optimize this rust code” each round. Zuse Engine used profiles, search history, MCP hints and a judge to preserve the strongest verified candidate. All methods could use threads from round one. Equal proposal counts do not imply equal tokens, compute or wall time. We reused the saved plain and MCP-only finalists and ran 1,400 additional proposals. One external crate fetch failed during selection and passed a separate check later. We preserved the original decision.

Finalists ran together in randomized order followed by its reverse, ten observations on each of three held-out inputs. Outputs had to match the original. For each task we took the median of 30 paired elapsed-time ratios, then weighted tasks equally in a geometric mean. Wins count ratios above one, including small differences. The 95% bootstrap interval across all 63 tasks was 1.203–1.434×. One search per method leaves model and run variation unmeasured.

The research harness used the full local MCP index. The public workflow uses hosted operation hints and crate lookups with a smaller offline fallback. These timings describe the tested harness. The public agent workflow and other projects can produce different results.

## Check the numbers

Run `cargo run --locked --manifest-path tools/Cargo.toml -- verify` from the repository root to recompute the ratios from [paired times in nanoseconds](timings_ns.csv). See [per-task results](applications.csv) and [aggregate results](summary.csv). These files support an arithmetic audit. The original applications, inputs and model sessions are outside this release.

P means plain, B means Zuse Engine with MCP, T adds Zuse APIs, and X also permits external crates. XP is plain elapsed time divided by X elapsed time. The CPU columns use process CPU time. Each retained build records its winning round and direct dependencies.

## Round-by-round comparison

<img src="../../../docs/art/rounds.svg?v=readable" width="100%" height="320" alt="Speedup over the original program after each optimization round">

The lines track **the program a user would have after each round**. Plain prompting carries the latest edit forward, even if it runs slower. Zuse Engine carries forward the build selected by its judge. A flat stretch can mean the judge kept an earlier build. The held-out timings here did not guide those choices.

We replayed the saved ten-round histories on Apple Silicon. Of the 63 valid final comparisons, two computational tasks (`s50p11` and `s50p33`) lacked a valid plain version in at least one intermediate round. Both lines use the same remaining 61 tasks at every point. Round zero is the original application.

We rebuilt 205 intermediate Zuse Engine executables from retained source and reused saved originals, plain builds and Zuse Engine finalists. For each of the three held-out inputs we checked output against the original, then ran two shuffled orders and their reverses. That gives 12 observations per build. When Zuse Engine retained a build across rounds, its measurements are reused. Each sample includes process startup. The replay uses a separate timing session and fewer observations than the 63-task final comparison.

For each task and round we take the median of the 12 paired original-to-build runtime ratios. Each line is the geometric mean of those 61 medians. To compare the methods directly, we separately compute the median paired plain-to-Zuse ratio per task. Dividing the two plotted values can give a slightly different result.

[Round timings in nanoseconds](rounds_ns.csv) include the retained Zuse Engine round (`X1` means the first proposal, `base` means the original). Run `cargo run --locked --manifest-path tools/Cargo.toml -- rounds` to print the two lines and the direct comparison for rounds 0–10. Run `cargo run --locked --manifest-path tools/Cargo.toml -- art` to regenerate the charts.

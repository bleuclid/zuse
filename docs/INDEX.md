# Zuse documentation

**Start here** [Connect Zuse MCP](../mcp/#connect-an-mcp-client) [Copy the prompt](../README.md#optimize-your-rust-project)

Your agent writes changes. Zuse Engine measures them against the fastest verified build. Zuse Research provides algorithms, patches and benchmark results to try.

| Goal | Start here |
|---|---|
| Run optimization cycles | [Agent instructions](../OPTIMIZE.md) · [Manual setup](ENGINE.md) |
| Use Zuse without an agent | [Library example](USAGE.md#try-the-library) · [Cargo demo](USAGE.md#run-the-demo) |
| Search crates or contribute results | [Connect Zuse](../mcp/#connect-an-mcp-client) · [What gets shared](FEEDBACK.md) |
| Find a faster operation | [Crate Map](ROUTER.md) · [Workload comparisons](../zuse-research/README.md) · [Known regressions](COVERAGE.md) |
| Select an implementation | [Build-time and runtime routing](ROUTING.md) |
| Compare the engine with plain prompting | [Ten rounds and final results](benchmarks/zuse-engine/) |
| Understand the evidence | [Baselines and scope](BASELINES.md) |
| Contribute a change | [Contribution guide](../CONTRIBUTING.md) · [Verification](VERIFY.md) · [Release notes](RELEASE.md) |

## Zuse Engine

| Stage | Where to look |
|---|---|
| Profile and choose the next trial | [Supervisor and judge](../engine/src/supervisor.rs) · [Planner](../engine/src/planning.rs) |
| Find candidates | [Zuse Research APIs](../engine/src/research_candidates.rs) · [Workload catalog](../engine/optimizations.json) · [MCP](../mcp/) |
| Verify and report | [Checklist](../engine/src/checklist.rs) · [Run instructions](ENGINE.md) |

## Zuse Research

Start with [Cargo features and examples](USAGE.md). The root library, standalone crates and patches have different installation steps.

| Category | Code | How to use it |
|---|---|---|
| Build | [zbuild](../zuse-research/zbuild/) · [Cargo tuner](../zuse-research/src/bin/cargo-zuse.rs) | Compare release profiles and select a build on two inputs. |
| Routing | [Calibration](../zuse-research/src/route.rs) · [Batch routes](../zuse-research/src/routing.rs) | Compare direct implementations or enable `phase3` for byte sorting, validation, formatting and search. |
| Sorting and statistics | [zsort](../zuse-research/zsort/) · [zstats](../zuse-research/zstats/) | Select a page or calculate ranks without fully sorting. |
| Text and I/O | [ztext](../zuse-research/ztext/) · [zio](../zuse-research/zio/) · [zmap](../zuse-research/zmap/) | Search text, read bounded lines or aggregate string keys. |
| Parsing and matching | [zjson](../zuse-research/zjson/) · [zpeg](../zuse-research/zpeg/) · [zglob](../zuse-research/zglob/) | Choose typed JSON parsing or dynamic lookups, tune a parser or match paths. |
| Language and inference | [zunicode](../zuse-research/zunicode/) · [ztoken](../zuse-research/ztoken/) · [zembed](../zuse-research/zembed/) | Check normalization, token IDs and embedding results before using the patches. |
| Compression and images | [zminiz](../zuse-research/zminiz/) · [zimage](../zuse-research/src/zimage.rs) | Reduce DEFLATE buffer use or decode JPEG into RGBA. |
| Systems | [zsystem](../zuse-research/zsystem/) · [zweb](../zuse-research/zweb/) · [zasync](../zuse-research/zasync/) | Reuse storage, select HTTP results or isolate CPU work from the event loop. |

## Third-party options

[hashbrown](../zuse-research/hashbrown/), [bytes](../zuse-research/bytes/), [mimalloc](../zuse-research/mimalloc/) and [zstd](../zuse-research/zstd/) are released libraries. The [comparison tables](../zuse-research/README.md) identify each baseline and distinguish Zuse changes from upstream behavior.

## Maintaining the repository

The [repository map](FILES.md) covers the code, benchmark evidence, shared tests, release tools and documentation. Run `cargo run --locked --manifest-path tools/Cargo.toml -- inventory --json` for individual paths or `cargo run --locked --manifest-path tools/Cargo.toml -- audit` to check the map and links.

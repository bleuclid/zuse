# Zuse project guide

| Goal | Start here |
|---|---|
| Optimize an existing Rust project | [Connect and optimize](../README.md#optimize-your-rust-project) · [Agent instructions](../OPTIMIZE.md) |
| Use Zuse without an agent | [Library example](USAGE.md#try-the-library) · [Cargo demo](USAGE.md#run-the-demo) |
| Search crates or contribute results | [Connect Zuse](../mcp/#connect-an-mcp-client) · [What gets shared](FEEDBACK.md) |
| Find a faster operation | [Crate Map](ROUTER.md) · [Workload comparisons](../zuse-toolkit/README.md) · [Known regressions](COVERAGE.md) |
| Select an implementation | [Build-time and runtime routing](ROUTING.md) |
| Compare the engine with plain prompting | [Ten rounds and final results](benchmarks/zuse-engine/) |
| Understand the evidence | [Baselines and scope](BASELINES.md) |
| Contribute a change | [Contribution guide](../CONTRIBUTING.md) · [Verification](VERIFY.md) · [Release notes](RELEASE.md) |

## Zuse Engine

| Stage | Where to look |
|---|---|
| Profile and choose the next trial | [Supervisor and judge](../engine/src/supervisor.rs) · [Planner](../engine/src/planning.rs) |
| Find candidates | [Toolkit APIs](../engine/src/toolkit.rs) · [Workload catalog](../engine/optimizations.json) · [MCP](../mcp/) |
| Verify and report | [Checklist](../engine/src/checklist.rs) · [Run instructions](ENGINE.md) |

## Zuse Toolkit

Start with [Cargo features and examples](USAGE.md). The root library, standalone crates and patches have different installation steps.

| Category | Code | How to use it |
|---|---|---|
| Build | [zbuild](../zuse-toolkit/zbuild/) · [Cargo tuner](../zuse-toolkit/src/bin/cargo-zuse.rs) | Compare release profiles and select a build on two inputs. |
| Routing | [Calibration](../zuse-toolkit/src/route.rs) · [Batch routes](../zuse-toolkit/src/routing.rs) | Compare direct implementations or enable `phase3` for byte sorting, validation, formatting and search. |
| Sorting and statistics | [zsort](../zuse-toolkit/zsort/) · [zstats](../zuse-toolkit/zstats/) | Select a page or calculate ranks without fully sorting. |
| Text and I/O | [ztext](../zuse-toolkit/ztext/) · [zio](../zuse-toolkit/zio/) · [zmap](../zuse-toolkit/zmap/) | Search text, read bounded lines or aggregate string keys. |
| Parsing and matching | [zjson](../zuse-toolkit/zjson/) · [zpeg](../zuse-toolkit/zpeg/) · [zglob](../zuse-toolkit/zglob/) | Choose typed JSON parsing or dynamic lookups, tune a parser or match paths. |
| Language and inference | [zunicode](../zuse-toolkit/zunicode/) · [ztoken](../zuse-toolkit/ztoken/) · [zembed](../zuse-toolkit/zembed/) | Check normalization, token IDs and embedding results before using the patches. |
| Compression and images | [zminiz](../zuse-toolkit/zminiz/) · [zimage](../zuse-toolkit/src/zimage.rs) | Reduce DEFLATE buffer use or decode JPEG into RGBA. |
| Systems | [zsystem](../zuse-toolkit/zsystem/) · [zweb](../zuse-toolkit/zweb/) · [zasync](../zuse-toolkit/zasync/) | Reuse storage, select HTTP results or isolate CPU work from the event loop. |

## Third-party options

[hashbrown](../zuse-toolkit/hashbrown/), [bytes](../zuse-toolkit/bytes/), [mimalloc](../zuse-toolkit/mimalloc/) and [zstd](../zuse-toolkit/zstd/) are released libraries. The [comparison tables](../zuse-toolkit/README.md) identify each baseline and distinguish Zuse changes from upstream behavior.

## Maintaining the repository

The [repository map](FILES.md) covers the code, benchmark evidence, shared tests, release tools and documentation. Run `cargo run --locked --manifest-path tools/Cargo.toml -- inventory --json` for individual paths or `cargo run --locked --manifest-path tools/Cargo.toml -- audit` to check the map and links.

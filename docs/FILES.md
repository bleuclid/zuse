# Repository map

All 375 tracked files are grouped by purpose. A folder includes its local tests, data and notices. Zuse Research entries include optional features, standalone crates and upstream patches. See the [project guide](INDEX.md) for how each is used.

Run `cargo run --manifest-path tools/Cargo.toml -- inventory --json` for individual file paths. When adding a new area, update [the rules](../tools/inventory.json), stage the new files and run `cargo run --manifest-path tools/Cargo.toml -- inventory --write`.

## Zuse Engine

| Purpose | Files | Locations |
|---|---:|---|
| Optional feedback | 1 | [`docs/FEEDBACK.md`](../docs/FEEDBACK.md) |
| Rust supervisor, research, routing and tests | 49 | [`engine/src/`](../engine/src/) · [`engine/examples/`](../engine/examples/) · [`engine/Cargo.*`](../engine/) · [`engine/README.md`](../engine/README.md) |
| Agent workflow | 2 | [`OPTIMIZE.md`](../OPTIMIZE.md) · [`docs/ENGINE.md`](../docs/ENGINE.md) |
| Workload matching | 2 | [`engine/optimizations.json`](../engine/optimizations.json) · [`docs/ROUTER.md`](../docs/ROUTER.md) |
| MCP service and client | 18 | [`mcp/`](../mcp/) |

## Zuse Research

| Purpose | Files | Locations |
|---|---:|---|
| Library and example | 5 | [`Cargo.toml`](../Cargo.toml) · [`Cargo.lock`](../Cargo.lock) · [`zuse-research/src/lib.rs`](../zuse-research/src/lib.rs) · [`zuse-research/examples/`](../zuse-research/examples/) · [`docs/USAGE.md`](../docs/USAGE.md) |
| Build profiles and selection | 9 | [`zuse-research/zbuild/`](../zuse-research/zbuild/) · [`zuse-research/profiles/`](../zuse-research/profiles/) · [`zuse-research/src/bin/`](../zuse-research/src/bin/) |
| Runtime routing and calibration | 3 | [`docs/ROUTING.md`](../docs/ROUTING.md) · [`zuse-research/src/route.rs`](../zuse-research/src/route.rs) · [`zuse-research/src/routing.rs`](../zuse-research/src/routing.rs) |
| Sorting and statistics | 12 | [`zuse-research/zsort/`](../zuse-research/zsort/) · [`zuse-research/zstats/`](../zuse-research/zstats/) · [`zuse-research/src/sort.rs`](../zuse-research/src/sort.rs) · [`zuse-research/src/stats.rs`](../zuse-research/src/stats.rs) · [`zuse-research/src/zstats.rs`](../zuse-research/src/zstats.rs) · [`zuse-research/src/bytesort_candidate.rs`](../zuse-research/src/bytesort_candidate.rs) |
| Text, search and formatting | 9 | [`zuse-research/ztext/`](../zuse-research/ztext/) · [`zuse-research/src/text.rs`](../zuse-research/src/text.rs) · [`zuse-research/src/itoa.rs`](../zuse-research/src/itoa.rs) · [`zuse-research/src/find.rs`](../zuse-research/src/find.rs) · [`zuse-research/src/decimal_candidate.rs`](../zuse-research/src/decimal_candidate.rs) · [`zuse-research/src/search_candidate.rs`](../zuse-research/src/search_candidate.rs) · [`zuse-research/src/utf8_candidate.rs`](../zuse-research/src/utf8_candidate.rs) |
| Line reading and aggregation | 11 | [`zuse-research/zio/`](../zuse-research/zio/) · [`zuse-research/zmap/`](../zuse-research/zmap/) |
| Parsing and matching | 56 | [`zuse-research/zjson/`](../zuse-research/zjson/) · [`docs/TYPED-JSON.md`](../docs/TYPED-JSON.md) · [`zuse-research/zpeg/`](../zuse-research/zpeg/) · [`zuse-research/zglob/`](../zuse-research/zglob/) · [`zuse-research/src/zglob.rs`](../zuse-research/src/zglob.rs) |
| Unicode, tokenization and embeddings | 22 | [`zuse-research/zunicode/`](../zuse-research/zunicode/) · [`zuse-research/ztoken/`](../zuse-research/ztoken/) · [`zuse-research/src/ztoken.rs`](../zuse-research/src/ztoken.rs) · [`zuse-research/zembed/`](../zuse-research/zembed/) |
| Compression and image decoding | 6 | [`zuse-research/zminiz/`](../zuse-research/zminiz/) · [`zuse-research/src/zimage.rs`](../zuse-research/src/zimage.rs) |
| Buffers and application integrations | 6 | [`zuse-research/zsystem/`](../zuse-research/zsystem/) · [`zuse-research/src/zsystem.rs`](../zuse-research/src/zsystem.rs) · [`zuse-research/zweb/`](../zuse-research/zweb/) · [`zuse-research/zasync/`](../zuse-research/zasync/) |

## Third-party options

| Purpose | Files | Locations |
|---|---:|---|
| Released libraries and guidance | 5 | [`zuse-research/bytes/`](../zuse-research/bytes/) · [`zuse-research/hashbrown/`](../zuse-research/hashbrown/) · [`zuse-research/mimalloc/`](../zuse-research/mimalloc/) · [`zuse-research/zstd/`](../zuse-research/zstd/) · [`docs/CHOICES.md`](../docs/CHOICES.md) |

## Benchmark evidence

| Purpose | Files | Locations |
|---|---:|---|
| Engine comparison and README graph | 7 | [`docs/benchmarks/zuse-engine/`](../docs/benchmarks/zuse-engine/) |
| Catalog and routing evidence | 87 | [`docs/BASELINES.md`](../docs/BASELINES.md) · [`docs/COVERAGE.md`](../docs/COVERAGE.md) · [`docs/benchmarks/router/`](../docs/benchmarks/router/) · [`docs/benchmarks/routing/`](../docs/benchmarks/routing/) · [`docs/benchmarks/phase-*/`](../docs/benchmarks/) · [`docs/benchmarks/run_support.rs`](../docs/benchmarks/run_support.rs) · [`tools/suite.rs`](../tools/suite.rs) |
| Engine and tuner demos | 8 | [`docs/benchmarks/cycles/`](../docs/benchmarks/cycles/) · [`docs/benchmarks/record-reuse/`](../docs/benchmarks/record-reuse/) |

## Verification and release

| Purpose | Files | Locations |
|---|---:|---|
| Shared tests and fixtures | 15 | [`zuse-research/tests/`](../zuse-research/tests/) · [`docs/benchmarks/typed/`](../docs/benchmarks/typed/) · [`docs/bases.tsv`](../docs/bases.tsv) |
| Checks and packaging | 10 | [`docs/VERIFY.md`](../docs/VERIFY.md) · [`docs/RELEASE.md`](../docs/RELEASE.md) · [`tools/audit.rs`](../tools/audit.rs) · [`tools/check*.rs`](../tools/) · [`tools/package_source.rs`](../tools/package_source.rs) · [`tools/verify_release.rs`](../tools/verify_release.rs) · [`tools/maintain.rs`](../tools/maintain.rs) · [`tools/Cargo.toml`](../tools/Cargo.toml) · [`tools/Cargo.lock`](../tools/Cargo.lock) |

## Project documentation

| Purpose | Files | Locations |
|---|---:|---|
| Navigation and inventory | 7 | [`README.md`](../README.md) · [`zuse-research/README.md`](../zuse-research/README.md) · [`docs/INDEX.md`](../docs/INDEX.md) · [`docs/FILES.md`](../docs/FILES.md) · [`tools/inventory.rs`](../tools/inventory.rs) · [`tools/inventory.json`](../tools/inventory.json) · [`tools/modules.json`](../tools/modules.json) |
| Artwork and preview | 19 | [`docs/art/`](../docs/art/) · [`tools/art.rs`](../tools/art.rs) · [`tools/preview.rs`](../tools/preview.rs) |
| Contribution, licensing and Git | 6 | [`AGENTS.md`](../AGENTS.md) · [`CONTRIBUTING.md`](../CONTRIBUTING.md) · [`LICENSE`](../LICENSE) · [`NOTICE.md`](../NOTICE.md) · [`.gitignore`](../.gitignore) · [`.gitattributes`](../.gitattributes) |

# Repository map

All 374 tracked files are grouped by purpose. A folder includes its local tests, data and notices. Toolkit entries include optional features, standalone crates and upstream patches. See the [project guide](INDEX.md) for how each is used.

Run `cargo run --manifest-path tools/Cargo.toml -- inventory --json` for individual file paths. When adding a new area, update [the rules](../tools/inventory.json), stage the new files and run `cargo run --manifest-path tools/Cargo.toml -- inventory --write`.

## Zuse Engine

| Purpose | Files | Locations |
|---|---:|---|
| Optional feedback | 1 | [`docs/FEEDBACK.md`](../docs/FEEDBACK.md) |
| Rust supervisor, research, routing and tests | 49 | [`engine/src/`](../engine/src/) · [`engine/examples/`](../engine/examples/) · [`engine/Cargo.*`](../engine/) · [`engine/README.md`](../engine/README.md) |
| Agent workflow | 2 | [`OPTIMIZE.md`](../OPTIMIZE.md) · [`docs/ENGINE.md`](../docs/ENGINE.md) |
| Workload matching | 2 | [`engine/optimizations.json`](../engine/optimizations.json) · [`docs/ROUTER.md`](../docs/ROUTER.md) |
| MCP service and client | 17 | [`mcp/`](../mcp/) |

## Zuse Toolkit

| Purpose | Files | Locations |
|---|---:|---|
| Library and example | 5 | [`Cargo.toml`](../Cargo.toml) · [`Cargo.lock`](../Cargo.lock) · [`zuse-toolkit/src/lib.rs`](../zuse-toolkit/src/lib.rs) · [`zuse-toolkit/examples/`](../zuse-toolkit/examples/) · [`docs/USAGE.md`](../docs/USAGE.md) |
| Build profiles and selection | 9 | [`zuse-toolkit/zbuild/`](../zuse-toolkit/zbuild/) · [`zuse-toolkit/profiles/`](../zuse-toolkit/profiles/) · [`zuse-toolkit/src/bin/`](../zuse-toolkit/src/bin/) |
| Runtime routing and calibration | 3 | [`docs/ROUTING.md`](../docs/ROUTING.md) · [`zuse-toolkit/src/route.rs`](../zuse-toolkit/src/route.rs) · [`zuse-toolkit/src/routing.rs`](../zuse-toolkit/src/routing.rs) |
| Sorting and statistics | 12 | [`zuse-toolkit/zsort/`](../zuse-toolkit/zsort/) · [`zuse-toolkit/zstats/`](../zuse-toolkit/zstats/) · [`zuse-toolkit/src/sort.rs`](../zuse-toolkit/src/sort.rs) · [`zuse-toolkit/src/stats.rs`](../zuse-toolkit/src/stats.rs) · [`zuse-toolkit/src/zstats.rs`](../zuse-toolkit/src/zstats.rs) · [`zuse-toolkit/src/bytesort_candidate.rs`](../zuse-toolkit/src/bytesort_candidate.rs) |
| Text, search and formatting | 9 | [`zuse-toolkit/ztext/`](../zuse-toolkit/ztext/) · [`zuse-toolkit/src/text.rs`](../zuse-toolkit/src/text.rs) · [`zuse-toolkit/src/itoa.rs`](../zuse-toolkit/src/itoa.rs) · [`zuse-toolkit/src/find.rs`](../zuse-toolkit/src/find.rs) · [`zuse-toolkit/src/decimal_candidate.rs`](../zuse-toolkit/src/decimal_candidate.rs) · [`zuse-toolkit/src/search_candidate.rs`](../zuse-toolkit/src/search_candidate.rs) · [`zuse-toolkit/src/utf8_candidate.rs`](../zuse-toolkit/src/utf8_candidate.rs) |
| Line reading and aggregation | 11 | [`zuse-toolkit/zio/`](../zuse-toolkit/zio/) · [`zuse-toolkit/zmap/`](../zuse-toolkit/zmap/) |
| Parsing and matching | 56 | [`zuse-toolkit/zjson/`](../zuse-toolkit/zjson/) · [`docs/TYPED-JSON.md`](../docs/TYPED-JSON.md) · [`zuse-toolkit/zpeg/`](../zuse-toolkit/zpeg/) · [`zuse-toolkit/zglob/`](../zuse-toolkit/zglob/) · [`zuse-toolkit/src/zglob.rs`](../zuse-toolkit/src/zglob.rs) |
| Unicode, tokenization and embeddings | 22 | [`zuse-toolkit/zunicode/`](../zuse-toolkit/zunicode/) · [`zuse-toolkit/ztoken/`](../zuse-toolkit/ztoken/) · [`zuse-toolkit/src/ztoken.rs`](../zuse-toolkit/src/ztoken.rs) · [`zuse-toolkit/zembed/`](../zuse-toolkit/zembed/) |
| Compression and image decoding | 6 | [`zuse-toolkit/zminiz/`](../zuse-toolkit/zminiz/) · [`zuse-toolkit/src/zimage.rs`](../zuse-toolkit/src/zimage.rs) |
| Buffers and application integrations | 6 | [`zuse-toolkit/zsystem/`](../zuse-toolkit/zsystem/) · [`zuse-toolkit/src/zsystem.rs`](../zuse-toolkit/src/zsystem.rs) · [`zuse-toolkit/zweb/`](../zuse-toolkit/zweb/) · [`zuse-toolkit/zasync/`](../zuse-toolkit/zasync/) |

## Third-party options

| Purpose | Files | Locations |
|---|---:|---|
| Released libraries and guidance | 5 | [`zuse-toolkit/bytes/`](../zuse-toolkit/bytes/) · [`zuse-toolkit/hashbrown/`](../zuse-toolkit/hashbrown/) · [`zuse-toolkit/mimalloc/`](../zuse-toolkit/mimalloc/) · [`zuse-toolkit/zstd/`](../zuse-toolkit/zstd/) · [`docs/CHOICES.md`](../docs/CHOICES.md) |

## Benchmark evidence

| Purpose | Files | Locations |
|---|---:|---|
| Engine comparison and README graph | 7 | [`docs/benchmarks/zuse-engine/`](../docs/benchmarks/zuse-engine/) |
| Catalog and routing evidence | 87 | [`docs/BASELINES.md`](../docs/BASELINES.md) · [`docs/COVERAGE.md`](../docs/COVERAGE.md) · [`docs/benchmarks/router/`](../docs/benchmarks/router/) · [`docs/benchmarks/routing/`](../docs/benchmarks/routing/) · [`docs/benchmarks/phase-*/`](../docs/benchmarks/) · [`docs/benchmarks/run_support.rs`](../docs/benchmarks/run_support.rs) · [`tools/suite.rs`](../tools/suite.rs) |
| Engine and tuner demos | 8 | [`docs/benchmarks/cycles/`](../docs/benchmarks/cycles/) · [`docs/benchmarks/record-reuse/`](../docs/benchmarks/record-reuse/) |

## Verification and release

| Purpose | Files | Locations |
|---|---:|---|
| Shared tests and fixtures | 15 | [`zuse-toolkit/tests/`](../zuse-toolkit/tests/) · [`docs/benchmarks/typed/`](../docs/benchmarks/typed/) · [`docs/bases.tsv`](../docs/bases.tsv) |
| Checks and packaging | 10 | [`docs/VERIFY.md`](../docs/VERIFY.md) · [`docs/RELEASE.md`](../docs/RELEASE.md) · [`tools/audit.rs`](../tools/audit.rs) · [`tools/check*.rs`](../tools/) · [`tools/package_source.rs`](../tools/package_source.rs) · [`tools/verify_release.rs`](../tools/verify_release.rs) · [`tools/maintain.rs`](../tools/maintain.rs) · [`tools/Cargo.toml`](../tools/Cargo.toml) · [`tools/Cargo.lock`](../tools/Cargo.lock) |

## Project documentation

| Purpose | Files | Locations |
|---|---:|---|
| Navigation and inventory | 7 | [`README.md`](../README.md) · [`zuse-toolkit/README.md`](../zuse-toolkit/README.md) · [`docs/INDEX.md`](../docs/INDEX.md) · [`docs/FILES.md`](../docs/FILES.md) · [`tools/inventory.rs`](../tools/inventory.rs) · [`tools/inventory.json`](../tools/inventory.json) · [`tools/modules.json`](../tools/modules.json) |
| Artwork and preview | 19 | [`docs/art/`](../docs/art/) · [`tools/art.rs`](../tools/art.rs) · [`tools/preview.rs`](../tools/preview.rs) |
| Contribution, licensing and Git | 6 | [`AGENTS.md`](../AGENTS.md) · [`CONTRIBUTING.md`](../CONTRIBUTING.md) · [`LICENSE`](../LICENSE) · [`NOTICE.md`](../NOTICE.md) · [`.gitignore`](../.gitignore) · [`.gitattributes`](../.gitattributes) |

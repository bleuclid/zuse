# Repository map

All 374 tracked files are grouped by purpose. A folder includes its local tests, data and notices. Toolkit entries include optional features, standalone crates and upstream patches. See the [project guide](INDEX.md) for how each is used.

Run `cargo run --manifest-path scripts/Cargo.toml -- inventory --json` for individual file paths. When adding a new area, update [the rules](../scripts/inventory.json), stage the new files and run `cargo run --manifest-path scripts/Cargo.toml -- inventory --write`.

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
| Library and example | 5 | [`Cargo.toml`](../Cargo.toml) · [`Cargo.lock`](../Cargo.lock) · [`src/lib.rs`](../src/lib.rs) · [`examples/`](../examples/) · [`docs/USAGE.md`](../docs/USAGE.md) |
| Build profiles and selection | 9 | [`zuse-toolkit/zbuild/`](../zuse-toolkit/zbuild/) · [`profiles/`](../profiles/) · [`src/bin/`](../src/bin/) |
| Runtime routing and calibration | 3 | [`docs/ROUTING.md`](../docs/ROUTING.md) · [`src/route.rs`](../src/route.rs) · [`src/routing.rs`](../src/routing.rs) |
| Sorting and statistics | 12 | [`zuse-toolkit/zsort/`](../zuse-toolkit/zsort/) · [`zuse-toolkit/zstats/`](../zuse-toolkit/zstats/) · [`src/sort.rs`](../src/sort.rs) · [`src/stats.rs`](../src/stats.rs) · [`src/zstats.rs`](../src/zstats.rs) · [`src/bytesort_candidate.rs`](../src/bytesort_candidate.rs) |
| Text, search and formatting | 9 | [`zuse-toolkit/ztext/`](../zuse-toolkit/ztext/) · [`src/text.rs`](../src/text.rs) · [`src/itoa.rs`](../src/itoa.rs) · [`src/find.rs`](../src/find.rs) · [`src/decimal_candidate.rs`](../src/decimal_candidate.rs) · [`src/search_candidate.rs`](../src/search_candidate.rs) · [`src/utf8_candidate.rs`](../src/utf8_candidate.rs) |
| Line reading and aggregation | 11 | [`zuse-toolkit/zio/`](../zuse-toolkit/zio/) · [`zuse-toolkit/zmap/`](../zuse-toolkit/zmap/) |
| Parsing and matching | 56 | [`zuse-toolkit/zjson/`](../zuse-toolkit/zjson/) · [`docs/TYPED-JSON.md`](../docs/TYPED-JSON.md) · [`zuse-toolkit/zpeg/`](../zuse-toolkit/zpeg/) · [`zuse-toolkit/zglob/`](../zuse-toolkit/zglob/) · [`src/zglob.rs`](../src/zglob.rs) |
| Unicode, tokenization and embeddings | 22 | [`zuse-toolkit/zunicode/`](../zuse-toolkit/zunicode/) · [`zuse-toolkit/ztoken/`](../zuse-toolkit/ztoken/) · [`src/ztoken.rs`](../src/ztoken.rs) · [`zuse-toolkit/zembed/`](../zuse-toolkit/zembed/) |
| Compression and image decoding | 6 | [`zuse-toolkit/zminiz/`](../zuse-toolkit/zminiz/) · [`src/zimage.rs`](../src/zimage.rs) |
| Buffers and application integrations | 6 | [`zuse-toolkit/zsystem/`](../zuse-toolkit/zsystem/) · [`src/zsystem.rs`](../src/zsystem.rs) · [`zuse-toolkit/zweb/`](../zuse-toolkit/zweb/) · [`zuse-toolkit/zasync/`](../zuse-toolkit/zasync/) |

## Third-party options

| Purpose | Files | Locations |
|---|---:|---|
| Released libraries and guidance | 5 | [`zuse-toolkit/bytes/`](../zuse-toolkit/bytes/) · [`zuse-toolkit/hashbrown/`](../zuse-toolkit/hashbrown/) · [`zuse-toolkit/mimalloc/`](../zuse-toolkit/mimalloc/) · [`zuse-toolkit/zstd/`](../zuse-toolkit/zstd/) · [`docs/CHOICES.md`](../docs/CHOICES.md) |

## Benchmark evidence

| Purpose | Files | Locations |
|---|---:|---|
| Engine comparison and README graph | 7 | [`docs/samples/zuse-engine/`](../docs/samples/zuse-engine/) |
| Catalog and routing evidence | 87 | [`docs/BASELINES.md`](../docs/BASELINES.md) · [`docs/COVERAGE.md`](../docs/COVERAGE.md) · [`docs/samples/router/`](../docs/samples/router/) · [`docs/samples/routing/`](../docs/samples/routing/) · [`docs/samples/phase-*/`](../docs/samples/) · [`docs/samples/run_support.rs`](../docs/samples/run_support.rs) · [`scripts/suite.rs`](../scripts/suite.rs) |
| Engine and tuner demos | 8 | [`docs/samples/cycles/`](../docs/samples/cycles/) · [`docs/samples/record-reuse/`](../docs/samples/record-reuse/) |

## Verification and release

| Purpose | Files | Locations |
|---|---:|---|
| Shared tests and fixtures | 15 | [`tests/`](../tests/) · [`docs/samples/typed/`](../docs/samples/typed/) · [`docs/bases.tsv`](../docs/bases.tsv) |
| Checks and packaging | 10 | [`docs/VERIFY.md`](../docs/VERIFY.md) · [`docs/RELEASE.md`](../docs/RELEASE.md) · [`scripts/audit.rs`](../scripts/audit.rs) · [`scripts/check*.rs`](../scripts/) · [`scripts/package_source.rs`](../scripts/package_source.rs) · [`scripts/verify_release.rs`](../scripts/verify_release.rs) · [`scripts/maintain.rs`](../scripts/maintain.rs) · [`scripts/Cargo.toml`](../scripts/Cargo.toml) · [`scripts/Cargo.lock`](../scripts/Cargo.lock) |

## Project documentation

| Purpose | Files | Locations |
|---|---:|---|
| Navigation and inventory | 7 | [`README.md`](../README.md) · [`zuse-toolkit/README.md`](../zuse-toolkit/README.md) · [`docs/INDEX.md`](../docs/INDEX.md) · [`docs/FILES.md`](../docs/FILES.md) · [`scripts/inventory.rs`](../scripts/inventory.rs) · [`scripts/inventory.json`](../scripts/inventory.json) · [`scripts/modules.json`](../scripts/modules.json) |
| Artwork and preview | 19 | [`art/`](../art/) · [`scripts/art.rs`](../scripts/art.rs) · [`scripts/preview.rs`](../scripts/preview.rs) |
| Contribution, licensing and Git | 6 | [`AGENTS.md`](../AGENTS.md) · [`CONTRIBUTING.md`](../CONTRIBUTING.md) · [`LICENSE`](../LICENSE) · [`NOTICE.md`](../NOTICE.md) · [`.gitignore`](../.gitignore) · [`.gitattributes`](../.gitattributes) |

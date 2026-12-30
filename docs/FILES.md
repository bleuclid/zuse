# Repository map

All 782 tracked files are grouped by purpose. A folder includes its local tests, data and notices. Toolkit entries include optional features, standalone crates and upstream patches. See the [project guide](INDEX.md) for how each is used.

Run `cargo run --manifest-path scripts/Cargo.toml -- inventory --json` for individual file paths. When adding a new area, update [the rules](../scripts/inventory.json), stage the new files and run `cargo run --manifest-path scripts/Cargo.toml -- inventory --write`.

## Zuse Engine

| Purpose | Files | Locations |
|---|---:|---|
| Optional feedback | 1 | [`docs/FEEDBACK.md`](../docs/FEEDBACK.md) |
| Rust supervisor, research, routing and tests | 53 | [`engine/src/`](../engine/src/) · [`engine/examples/`](../engine/examples/) · [`engine/Cargo.*`](../engine/) · [`engine/README.md`](../engine/README.md) · [`engine/catalog-cycle.json`](../engine/catalog-cycle.json) · [`engine/measurements.json`](../engine/measurements.json) · [`engine/self-report.json`](../engine/self-report.json) |
| Agent workflow | 2 | [`OPTIMIZE.md`](../OPTIMIZE.md) · [`docs/ENGINE.md`](../docs/ENGINE.md) |
| Workload matching | 2 | [`engine/optimizations.json`](../engine/optimizations.json) · [`docs/ROUTER.md`](../docs/ROUTER.md) |
| MCP service and client | 17 | [`mcp/`](../mcp/) |

## Zuse Toolkit

| Purpose | Files | Locations |
|---|---:|---|
| Library and example | 5 | [`Cargo.toml`](../Cargo.toml) · [`Cargo.lock`](../Cargo.lock) · [`src/lib.rs`](../src/lib.rs) · [`examples/`](../examples/) · [`docs/USAGE.md`](../docs/USAGE.md) |
| Build profiles and selection | 15 | [`zuse-toolkit/zbuild/`](../zuse-toolkit/zbuild/) · [`profiles/`](../profiles/) · [`src/bin/`](../src/bin/) |
| Runtime routing and calibration | 3 | [`docs/ROUTING.md`](../docs/ROUTING.md) · [`src/route.rs`](../src/route.rs) · [`src/routing.rs`](../src/routing.rs) |
| Sorting and statistics | 12 | [`zuse-toolkit/zsort/`](../zuse-toolkit/zsort/) · [`zuse-toolkit/zstats/`](../zuse-toolkit/zstats/) · [`src/sort.rs`](../src/sort.rs) · [`src/stats.rs`](../src/stats.rs) · [`src/zstats.rs`](../src/zstats.rs) · [`src/bytesort_candidate.rs`](../src/bytesort_candidate.rs) |
| Text, search and formatting | 9 | [`zuse-toolkit/ztext/`](../zuse-toolkit/ztext/) · [`src/text.rs`](../src/text.rs) · [`src/itoa.rs`](../src/itoa.rs) · [`src/find.rs`](../src/find.rs) · [`src/decimal_candidate.rs`](../src/decimal_candidate.rs) · [`src/search_candidate.rs`](../src/search_candidate.rs) · [`src/utf8_candidate.rs`](../src/utf8_candidate.rs) |
| Line reading and aggregation | 11 | [`zuse-toolkit/zio/`](../zuse-toolkit/zio/) · [`zuse-toolkit/zmap/`](../zuse-toolkit/zmap/) |
| Parsing and matching | 56 | [`zuse-toolkit/zjson/`](../zuse-toolkit/zjson/) · [`docs/TYPED-JSON.md`](../docs/TYPED-JSON.md) · [`zuse-toolkit/zpeg/`](../zuse-toolkit/zpeg/) · [`zuse-toolkit/zglob/`](../zuse-toolkit/zglob/) · [`src/zglob.rs`](../src/zglob.rs) |
| Unicode, tokenization and embeddings | 23 | [`zuse-toolkit/zunicode/`](../zuse-toolkit/zunicode/) · [`zuse-toolkit/ztoken/`](../zuse-toolkit/ztoken/) · [`src/ztoken.rs`](../src/ztoken.rs) · [`zuse-toolkit/zembed/`](../zuse-toolkit/zembed/) |
| Compression and image decoding | 6 | [`zuse-toolkit/zminiz/`](../zuse-toolkit/zminiz/) · [`src/zimage.rs`](../src/zimage.rs) |
| Buffers and application integrations | 6 | [`zuse-toolkit/zsystem/`](../zuse-toolkit/zsystem/) · [`src/zsystem.rs`](../src/zsystem.rs) · [`zuse-toolkit/zweb/`](../zuse-toolkit/zweb/) · [`zuse-toolkit/zasync/`](../zuse-toolkit/zasync/) |

## Third-party options

| Purpose | Files | Locations |
|---|---:|---|
| Released libraries and guidance | 5 | [`zuse-toolkit/bytes/`](../zuse-toolkit/bytes/) · [`zuse-toolkit/hashbrown/`](../zuse-toolkit/hashbrown/) · [`zuse-toolkit/mimalloc/`](../zuse-toolkit/mimalloc/) · [`zuse-toolkit/zstd/`](../zuse-toolkit/zstd/) · [`docs/CHOICES.md`](../docs/CHOICES.md) |

## Benchmark evidence

| Purpose | Files | Locations |
|---|---:|---|
| Methodology and comparisons | 4 | [`docs/BASELINES.md`](../docs/BASELINES.md) · [`docs/bases.tsv`](../docs/bases.tsv) · [`docs/COMBINED.md`](../docs/COMBINED.md) · [`docs/COVERAGE.md`](../docs/COVERAGE.md) |
| Ten rounds and final comparisons | 8 | [`docs/samples/zuse-engine/`](../docs/samples/zuse-engine/) |
| Cycle demonstration | 3 | [`docs/samples/cycles/`](../docs/samples/cycles/) |
| Build profiles and selection | 7 | [`docs/samples/build-select/`](../docs/samples/build-select/) · [`docs/samples/clean-ci.csv`](../docs/samples/clean-ci.csv) · [`scripts/profiles.rs`](../scripts/profiles.rs) |
| Six-program studies | 103 | [`docs/samples/selected-six-*/`](../docs/samples/) · [`docs/samples/routed-six-*/`](../docs/samples/) · [`docs/samples/refresh-*/`](../docs/samples/) · [`scripts/programs.rs`](../scripts/programs.rs) · [`scripts/combined.rs`](../scripts/combined.rs) · [`scripts/retest.rs`](../scripts/retest.rs) |
| Earlier application runs | 11 | [`docs/samples/cat.json`](../docs/samples/cat.json) · [`docs/samples/hyb.json`](../docs/samples/hyb.json) · [`docs/samples/layout.json`](../docs/samples/layout.json) · [`docs/samples/num.json`](../docs/samples/num.json) · [`docs/samples/run*.json`](../docs/samples/) · [`docs/samples/tuned.json`](../docs/samples/tuned.json) · [`docs/samples/selector-pie-*.json`](../docs/samples/) |
| HTTP and catalog workloads | 13 | [`docs/samples/catalog-*`](../docs/samples/) · [`docs/samples/numeric-*`](../docs/samples/) · [`docs/samples/v3-*`](../docs/samples/) · [`docs/samples/requests-*.jsonl`](../docs/samples/) |
| Crate comparisons and routing | 252 | [`docs/samples/run_support.rs`](../docs/samples/run_support.rs) · [`docs/samples/router/`](../docs/samples/router/) · [`docs/samples/routing/`](../docs/samples/routing/) · [`docs/samples/phase-*/`](../docs/samples/) · [`docs/samples/combined/`](../docs/samples/combined/) · [`docs/samples/coverage/`](../docs/samples/coverage/) · [`scripts/coverage.rs`](../scripts/coverage.rs) · [`scripts/public_baselines.rs`](../scripts/public_baselines.rs) |
| Sorting and ranks | 11 | [`docs/samples/j*.txt`](../docs/samples/) · [`docs/samples/rank-*.txt`](../docs/samples/) · [`docs/samples/latency-*.txt`](../docs/samples/) · [`scripts/pages.rs`](../scripts/pages.rs) · [`scripts/offset.rs`](../scripts/offset.rs) |
| JSON | 34 | [`docs/samples/pointers/`](../docs/samples/pointers/) · [`docs/samples/typed/`](../docs/samples/typed/) · [`scripts/pointers.rs`](../scripts/pointers.rs) · [`scripts/typed_json.rs`](../scripts/typed_json.rs) |
| Tokenization and normalization | 9 | [`docs/samples/bert-*.csv`](../docs/samples/) · [`docs/samples/mbert-*.csv`](../docs/samples/) · [`docs/samples/minilm-*.csv`](../docs/samples/) · [`docs/samples/normalization.json`](../docs/samples/normalization.json) · [`scripts/bert_ids.rs`](../scripts/bert_ids.rs) · [`scripts/bert_languages.rs`](../scripts/bert_languages.rs) |
| Huffman coding | 4 | [`docs/samples/huffman/`](../docs/samples/huffman/) · [`docs/samples/lane.txt`](../docs/samples/lane.txt) · [`scripts/huffman.rs`](../scripts/huffman.rs) |
| Allocation and queue depth | 28 | [`docs/samples/allocator-three.csv`](../docs/samples/allocator-three.csv) · [`docs/samples/slots/`](../docs/samples/slots/) · [`docs/samples/depth/`](../docs/samples/depth/) · [`docs/samples/steady-*.csv`](../docs/samples/) · [`docs/samples/pace-*.csv`](../docs/samples/) · [`scripts/allocators.rs`](../scripts/allocators.rs) · [`scripts/depth.rs`](../scripts/depth.rs) · [`scripts/slots.rs`](../scripts/slots.rs) |
| Record reuse and counting | 13 | [`docs/samples/compare-reuse*.json`](../docs/samples/) · [`docs/samples/counting.json`](../docs/samples/counting.json) · [`docs/samples/record-reuse/`](../docs/samples/record-reuse/) · [`docs/samples/reuse.txt`](../docs/samples/reuse.txt) |

## Verification and release

| Purpose | Files | Locations |
|---|---:|---|
| Shared tests and fixtures | 12 | [`tests/`](../tests/) |
| Checks and packaging | 10 | [`docs/VERIFY.md`](../docs/VERIFY.md) · [`docs/RELEASE.md`](../docs/RELEASE.md) · [`scripts/audit.rs`](../scripts/audit.rs) · [`scripts/check*.rs`](../scripts/) · [`scripts/package_source.rs`](../scripts/package_source.rs) · [`scripts/verify_release.rs`](../scripts/verify_release.rs) · [`scripts/maintain.rs`](../scripts/maintain.rs) · [`scripts/Cargo.toml`](../scripts/Cargo.toml) · [`scripts/Cargo.lock`](../scripts/Cargo.lock) |

## Project documentation

| Purpose | Files | Locations |
|---|---:|---|
| Navigation and inventory | 7 | [`README.md`](../README.md) · [`zuse-toolkit/README.md`](../zuse-toolkit/README.md) · [`docs/INDEX.md`](../docs/INDEX.md) · [`docs/FILES.md`](../docs/FILES.md) · [`scripts/inventory.rs`](../scripts/inventory.rs) · [`scripts/inventory.json`](../scripts/inventory.json) · [`scripts/modules.json`](../scripts/modules.json) |
| Artwork and preview | 21 | [`art/`](../art/) · [`scripts/art.rs`](../scripts/art.rs) · [`scripts/preview.rs`](../scripts/preview.rs) |
| Contribution, licensing and Git | 6 | [`AGENTS.md`](../AGENTS.md) · [`CONTRIBUTING.md`](../CONTRIBUTING.md) · [`LICENSE`](../LICENSE) · [`NOTICE.md`](../NOTICE.md) · [`.gitignore`](../.gitignore) · [`.gitattributes`](../.gitattributes) |

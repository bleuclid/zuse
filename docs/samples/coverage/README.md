# Supplemental measurements

[Workloads, controls and column definitions](../../COVERAGE.md) · [API data](api/) · [Analysis script](../../../scripts/coverage.rs)

| Samples | What was measured |
|:--|:--|
| [A](A.csv) and [B](B.csv) | [80 generated patch cases](compare.rs), opposite order |
| [Extra A](extra-A.csv) and [extra B](extra-B.csv) | [24 text cases](extra.rs) per input split |
| [17723](near-17723.csv) and [83129](near-83129.csv) | [49 nearly sorted hook cases](near.rs) per seed |
| [Original 1](allocx-17723.csv) and [original 2](allocx-83129.csv) | Historical allocator diagnostics (source archived separately) |
| [Guarded 1](guarded-17723.csv) and [guarded 2](guarded-83129.csv) | Historical guarded allocator diagnostics |

The Rust files show the measured operations. They depend on separately built libraries and fixtures and are excluded from the default crate.

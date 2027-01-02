<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/algorithms-motion.svg?v=grid">
  <img src="../../docs/art/algorithms.svg?v=grid" width="100%" alt="Algorithms">
</picture>

# zmap · String aggregation

**Zuse** · Enable [`zmap`](../../docs/USAGE.md#optional-crate-bundles) or use the standalone crate.

**1.174×** · Rust HashMap::entry with owned strings, ten books

**When to use it**

Use borrowed lookups when the same string keys recur often and copying each key would waste memory.

Adapt between probing borrowed keys and the owned entry API. The crate supports owned strings, boxed strings and borrowed strings that cannot outlive the source.

Borrowed aggregation was close to direct borrowed entry. Test key cardinality, first-insertion cost and memory retention. Run the integration tests from this crate with `cargo test --release --locked`.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

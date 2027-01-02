<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/crates-motion.svg?v=grid">
  <img src="../../docs/art/crates.svg?v=grid" width="100%" alt="Crates">
</picture>

# hashbrown · Repeated string keys

**Third-party** · [hashbrown 0.17.2](https://docs.rs/hashbrown/0.17.2/hashbrown/struct.HashMap.html#method.entry_ref)

**2.42–3.10×** vs Rust HashMap::entry with an owned string allocated on every update.

**When to use it**

Use entry_ref when counting recurring string keys in an owned map. Compare a borrowed Rust lookup before adding a dependency.

For a map with String keys, use `*counts.entry_ref(key).or_insert(0) += 1` where `key` is a borrowed str. The map copies the key only on insertion.

The [paired tests](../../docs/benchmarks/router/matched-controls/) used the same capacity and RandomState for each implementation. Standard Rust with get_mut and insertion on a miss was competitive on repeated keys. [zmap](../zmap/) remains available for standard maps.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

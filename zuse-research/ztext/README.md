<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/algorithms-motion.svg?v=grid">
  <img src="../../docs/art/algorithms.svg?v=grid" width="100%" alt="Algorithms">
</picture>

# ztext · Identifier conversion, search and formatting

**Zuse patch** · The benchmark uses patched heck. The [`ztext` feature](../../docs/USAGE.md#optional-crate-bundles) provides separate search and formatting APIs.

**3.227×** · heck 0.5.0, Python identifiers

**When to use it**

Convert large batches of identifiers between naming conventions when case conversion dominates processing time.

Apply [heck-ascii-runs.patch](heck-ascii-runs.patch) to heck 0.5.0 for the identifier benchmark.

Build `zuse::find::Finder` once for repeated substring searches. Reuse `zuse::itoa::Buffer` for repeated formatting. These utilities validate text boundaries and formatted UTF-8.

[Search](../src/find.rs) · [Formatting](../src/itoa.rs). The two separate patches target heck 0.5.0 and nu-ansi-term 0.50.3. Keep CRLF source endings for the ANSI patch. Check Unicode case boundaries, customized styles and short or failing writers.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

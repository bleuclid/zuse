<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/crates-motion.svg?v=grid">
  <img src="../../docs/art/crates.svg?v=grid" width="100%" alt="Crates">
</picture>

# zpeg · Parsing expression grammars

**Zuse patch** · [Apply the patches](../../docs/VERIFY.md#dependency-patches) to pest in the order described below.

**1.38–1.42× JSON, 1.266–1.269× TOML** · pest 2.9.7, default diagnostics

**When to use it**

Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns.

The zpeg patches target the pest 2.9.7 parsing expression grammar (PEG) library. They move diagnostic allocation out of hot paths and defer token descriptions until an error actually retains them.

Apply 01-outline.patch followed by 02-lazy.patch at the pest workspace root. Both patches were measured together. Compare parse trees, errors and positions. The suite passed 218 tests with 13 ignored.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

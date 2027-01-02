<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/crates-motion.svg?v=grid">
  <img src="../../docs/art/crates.svg?v=grid" width="100%" alt="Crates">
</picture>

# zminiz · DEFLATE buffers

**Zuse patch** · [Apply the patches](../../docs/VERIFY.md#dependency-patches) to miniz_oxide in the order described below.

**38.5% less memory** · miniz_oxide 7600725, level 1 after reset

**When to use it**

Use for many level 1 streams. Switching compression levels can increase active memory.

On miniz_oxide source 7600725, 01-slim.patch bounds one-shot storage. The optional 02-stream.patch postpones allocating full links for fast and stored streams.

Apply in numeric order. Level 1 resident memory after reset fell from 312.0 to 191.9 KiB per stream. Verify exact output, reset, level changes and wraparound. The separate inflate.patch targets short matches. These patches are independent experiments. Do not submit them upstream.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

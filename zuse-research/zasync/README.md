<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/systems-motion.svg?v=grid">
  <img src="../../docs/art/systems.svg?v=grid" width="100%" alt="Systems">
</picture>

# zasync · Async responsiveness

**Zuse integration** · [Application changes](async.diff) using Tokio and Rayon.

**14.07 → 1.26 ms p99** · Inline CPU work on one Tokio event loop, eight streams

**When to use it**

Use a bounded worker when CPU work stalls a Tokio event loop. Throughput fell 1.63% in this test.

The Tokio prototype hands CPU-heavy handlers to one bounded Rayon worker. A permit covers execution and one additional request can wait in the worker queue.

The diff needs Rayon and application-specific admission control. Bound incoming work and cancellation separately.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

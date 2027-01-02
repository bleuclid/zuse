<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/systems-motion.svg?v=grid">
  <img src="../../docs/art/systems.svg?v=grid" width="100%" alt="Systems">
</picture>

# bytes · Buffer preallocation for fragmented reads

**Third-party** · [bytes 1.12.2](https://docs.rs/bytes/1.12.2/)

**2.91–3.14×** · bytes 1.12.2, initially empty BytesMut buffer

**When to use it**

Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows.

[Bounded reader example](../zio/fragmented.rs)

Four local file workloads used length-prefixed messages, fragments of 1–57 bytes and a 32-message queue.

Try `BytesMut::with_capacity(4096)` on the first nonempty read. Extract complete messages with `split_to` and `freeze`. If busy connections already start with 8 KiB, keep that setting unless your own measurements favor a change. It was slightly faster in these tests.

The speedup measures the allocation strategy. The separate [blocking reader example](../zio/fragmented.rs) demonstrates bounded framing and treats `WouldBlock` as terminal. For newline-delimited records that must resume after `WouldBlock`, see [zio](../zio/).

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

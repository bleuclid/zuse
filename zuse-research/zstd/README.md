<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../../docs/art/crates-motion.svg?v=grid">
  <img src="../../docs/art/crates.svg?v=grid" width="100%" alt="Crates">
</picture>

# zstd · Zstandard compression

**Third-party** · [zstd 0.14.5](https://docs.rs/zstd/0.14.5/)

**3.46–3.50×** for full-frame decoding with [zstd 0.14.5](https://crates.io/crates/zstd/0.14.5) against [ruzstd 0.9.1](https://crates.io/crates/ruzstd/0.9.1) on Apple Silicon. Both are third-party crates. Zuse supplies the benchmark and routing guidance.

**When to use it**

Test zstd when decoding many small Zstandard frames and native dependencies are acceptable. Keep ruzstd when pure Rust is required.

## Matched comparison

We compressed each file once at level 3 and gave both decoders the same bytes. Both reconstructed the original contents. The benchmark includes creating a fresh streaming decoder for each frame, reading into a reusable output buffer and checking for end of frame. Compression, file I/O, output allocation and byte comparisons are outside the timer.

| Input | Forward | Reverse |
|---|---:|---:|
| Cargo lockfile | 3.76× | 3.71× |
| Rust source | 3.33× | 3.30× |
| CSV | 3.20× | 3.16× |
| JSON Lines | 3.84× | 3.82× |
| SVG | 3.44× | 3.37× |
| Geometric mean | **3.50×** | **3.46×** |

Each cell is the median of 24 paired ratios of ruzstd time divided by zstd time after two warmups. The second run reversed file order and which decoder went first. zstd won all 240 pairs on this machine. Inputs ranged from 6,987 to 115,479 uncompressed bytes. Large streams, reused decoder contexts, dictionaries and compression speed were outside this test.

[Zuse Research](../) [Crate Map](../../docs/ROUTER.md) [Benchmark guide](../../docs/BASELINES.md)

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/zuse-motion.svg?v=transparent">
  <img src="docs/art/zuse.svg?v=transparent" width="100%" alt="Zuse — Rust performance toolkit">
</picture>

**Zuse helps coding agents make Rust programs faster.** Your agent profiles the code, then tries one change at a time. It keeps a change only if tests pass and the speedup holds on a second input.

### Optimize your Rust project

Paste this into your coding agent. It needs terminal access, Git and Rust 1.88 or newer.

```text
Optimize this Rust project using https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md
```

Your agent reports before-and-after timings, trade-offs and what it tried.

### Zuse vs. plain prompting

After ten rounds, Zuse reached **3.70×** the original speed. Repeating “optimize this Rust code” reached **2.83×**. Both are geometric means across 61 tasks with synthetic inputs on Apple Silicon.

[![Speedup over the original code by round. Zuse rises from 1× to 3.70× and plain prompting from 1× to 2.83×.](docs/art/rounds.svg)](docs/benchmarks/zuse-engine/)

On held-out inputs, **Zuse won 58 of 63 tasks**. Programs ran **30.7% faster** than with plain prompting (1.307× geometric mean). Two tasks qualified only for the final comparison. [See the method and timings](docs/benchmarks/zuse-engine/).

### Zuse Toolkit

You can use the [Rust library](docs/USAGE.md#try-the-library) directly. Here, `page_by` skips the cheapest item and returns the indices of the next two. Equal prices keep their original order.

```rust
let prices = [20, 10, 20, 30];
let page = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(page, [0, 2]);
```

| Operation | Measured result | Baseline |
|:--|:--|:--|
| [zsort](zuse-toolkit/zsort/) · Select a stable page | **6.22–6.23×** | Rust sort_by_key on random keys |
| [zglob](zuse-toolkit/zglob/) · Match paths | **4.55–4.60×** | glob 0.3.4, mixed patterns on real paths |
| [zminiz](zuse-toolkit/zminiz/) · Reuse compression streams | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset |

These results measure individual operations. Both zglob and zminiz require upstream patches. [Browse the full toolkit and its trade-offs](zuse-toolkit/).

### How the engine works

[Zuse Engine](engine/) profiles the fastest verified build after each round. It can try a toolkit function, compare crates or write a change specific to your code. If a trial loses, the next round starts from the previous winner.

For live crate search, [connect the optional MCP server](mcp/#connect-an-mcp-client) at `https://zuse-mcp.pages.dev/zuse/mcp`. The bundled catalog works offline. Sharing code changes and results requires [your approval](docs/FEEDBACK.md).

[Documentation](docs/INDEX.md) [Crate Map](docs/ROUTER.md) [Contributing](CONTRIBUTING.md) [MIT License](LICENSE) [Third-party terms](NOTICE.md#separate-terms)

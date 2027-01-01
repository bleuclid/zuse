<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/zuse-motion.svg?v=transparent">
  <img src="docs/art/zuse.svg?v=transparent" width="100%" alt="Zuse — Rust performance toolkit">
</picture>

**Zuse helps coding agents make Rust programs faster.** Your agent profiles the code, then tries one change at a time. It keeps a change only if tests pass and the speedup holds on a second input.

### Optimize your Rust project

**1. Connect Zuse MCP once**

[Add a remote MCP server](mcp/#connect-an-mcp-client) in your coding agent. Choose **No sign-in** and keep write confirmations enabled.

```
https://zuse-mcp.pages.dev/zuse/mcp
```

**2. Paste this prompt**

Open your project in a coding agent with terminal access, Git and Rust 1.88 or newer.

```text
Optimize this Rust project using https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md
```

Your agent reports before-and-after timings, trade-offs and what it tried.

### Zuse vs. plain prompting

After ten rounds, Zuse reached **3.70×** the original speed. Repeating “optimize this Rust code” reached **2.83×**. Both are geometric means across 61 tasks with synthetic inputs on Apple Silicon.

[<img src="docs/art/rounds.svg?v=readable" width="100%" height="320" alt="Speedup over the original code by round. Zuse rises from 1× to 3.70× and plain prompting from 1× to 2.83×.">](docs/benchmarks/zuse-engine/)

On held-out inputs, **Zuse won 58 of 63 tasks**. Programs ran **30.7% faster** than with plain prompting (1.307× geometric mean). Two tasks qualified only for the final comparison. [See the method and timings](docs/benchmarks/zuse-engine/).

### How Zuse works

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/workflow-tree-motion.svg?v=readable">
  <img src="docs/art/workflow-tree.svg?v=readable" width="100%" height="365" alt="Zuse Engine profiles the application, consults MCP and the toolkit, benchmarks candidates against the fastest verified build, then profiles again.">
</picture>

[Zuse Engine](engine/) is the experiment harness behind your coding agent. **Your agent proposes and writes changes. Zuse tests them and tracks the fastest verified build.** By default, the agent runs up to ten cycles. What it measures in one cycle determines what it tries next.

**Inside each cycle**

1. **Profile the current winner.** Start with the original release build. Measure where the application spends its time and review what earlier attempts taught the agent.
2. **Try one change.** The agent targets the largest measured bottleneck in an isolated copy. It can eliminate unnecessary work, write a custom algorithm, use the Zuse Toolkit or test a Rust crate.
3. **Race the two builds.** Zuse runs the tests, checks that outputs match and alternates the two builds on two inputs. By default, a change must reach a median speedup of at least 1.03× and win at least 75% of timing pairs on each input.
4. **Profile again.** A winner becomes the next baseline. If the change loses, Zuse records why and keeps the previous build. The agent uses that history to choose its next experiment.

For example, a search page might spend most of its time sorting thousands of results to display just 20. The agent could try `zsort` to select only that page. If it wins and JSON serialization now takes the most time, the next cycle targets serialization.

**How the agent searches 400,000+ Rust crates**

[Zuse MCP](mcp/) gives the agent access to a snapshot of **420,684 crate names** and **57.5 million functions, methods, types and macros**. A separate catalog covers **151 operations** with candidate libraries, benchmark results and trade-offs. The agent uses the catalog to narrow the search, then looks up crate names and relevant functions without downloading the full index. Your application's own benchmarks decide which changes stay.

Searches use public terms, crate names and symbols. Sharing code changes and benchmark results requires [your approval](docs/FEEDBACK.md).

**The final check**

Before tuning starts, the agent sets aside an input. Once the cycles end, Zuse compares the fastest verified build with the original on that unseen input. Your report shows the measured speedup, what the agent kept or rejected, and the costs in memory, build time and binary size.

### Zuse Toolkit

You can use the [Rust library](docs/USAGE.md#try-the-library) directly. Here, `page_by` skips the cheapest item and returns the indices of the next two. Equal prices keep their original order.

```rust
let prices = [20, 10, 20, 30];
let page = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(page, [0, 2]);
```

The [full toolkit](zuse-toolkit/) includes setup instructions and trade-offs. Each result below measures one operation. **Zuse patch** means the result requires changes to an upstream crate.

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/algorithms-motion.svg?v=transparent">
  <img src="docs/art/algorithms.svg?v=transparent" width="100%" alt="Algorithms">
</picture>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsort](zuse-toolkit/zsort/) | Zuse | **6.22–6.23×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [Routed byte sort](docs/benchmarks/routing/) | Zuse | **3.909–3.954×** | voracious_radix_sort 2.1.12 | Sort 83-byte rows with repeated runs of 11 equal bytes. The router kept the control for 12-byte rows. |
| [zstats](zuse-toolkit/zstats/) | Zuse | **1.119–1.144× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [zstats](zuse-toolkit/zstats/#when-counting-wins) | Zuse | **13.45–13.77× · 128 narrow-range ranks on Mac** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [ztext](zuse-toolkit/ztext/) | Zuse patch | **3.227×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [Routed UTF-8 validation](docs/benchmarks/routing/) | Zuse | **1.324–1.383×** | smoothutf8 0.2.3 | Check short ASCII fields for validity. The router kept smoothutf8 for Chinese text. |
| [Routed literal search](docs/benchmarks/routing/) | Zuse | **1.144–1.157×** | daachorse 5.1.0 | Reuse 16 patterns across short records when only a yes or no is needed. |
| [zio](zuse-toolkit/zio/) | Zuse | **1.98–2.03× vs Rust, 1.06× vs bstr** | Rust BufRead::read_until and bstr 1.14.0 on five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/crates-motion.svg?v=transparent">
  <img src="docs/art/crates.svg?v=transparent" width="100%" alt="Crates">
</picture>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zpeg](zuse-toolkit/zpeg/) | Zuse patch | **1.38–1.42× JSON, 1.266–1.269× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [zjson](zuse-toolkit/zjson/) | Zuse patch + API | **1.333–1.339× typed, 1.500–1.514× dynamic** | serde_json 1.0.157, 100 issues or nine documents | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [zglob](zuse-toolkit/zglob/) | Zuse patch | **4.55–4.60×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [zunicode](zuse-toolkit/zunicode/) | Zuse patch | **2.478× NFC, 2.546× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [ztoken](zuse-toolkit/ztoken/) | Zuse + upstream | **3.396–3.402× BERT, 2.773–2.776× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Use for repeated WordPiece ID batches without offsets. Keep legacy punctuation off as tested. Enabling it can change IDs for 142 characters compared with 1.0.0. |
| [zminiz](zuse-toolkit/zminiz/) | Zuse patch | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Use for many level 1 streams. Switching compression levels can increase active memory. |
| [zembed](zuse-toolkit/zembed/) | Zuse patch | **1.371× short prose, 1.483× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/systems-motion.svg?v=transparent">
  <img src="docs/art/systems.svg?v=transparent" width="100%" alt="Systems">
</picture>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsystem](zuse-toolkit/zsystem/) | Zuse | **1.329× full allocation, 3.354–3.371× record reuse** | Stock Rust with fresh strings and owned map keys per lookup on Apple Silicon | Reuse field buffers and count recurring keys when formatting many short records. |
| [zweb](zuse-toolkit/zweb/) | Zuse integration | **1.525× combined, 1.462× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [zasync](zuse-toolkit/zasync/) | Zuse integration | **14.07 → 1.26 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Use a bounded worker when CPU work stalls a Tokio event loop. Throughput fell 1.63% in this test. |

[Documentation](docs/INDEX.md) [Crate Map](docs/ROUTER.md) [Contributing](CONTRIBUTING.md) [MIT License](LICENSE) [Third-party terms](NOTICE.md#separate-terms)

```text
    ██████  ██  ██  ██████  ██████        ░░▒▒▓███    "Automation must bite its own tail, that is,
       ██   ██  ██  ██      ██          ░░▒▒▒▓▓███    it must be applied to the manufacture of
      ██    ██  ██  ██████  █████        ░░▒▓▓████    the means of production themselves"
     ██     ██  ██      ██  ██             ░▒▒▓▓██
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████    - Konrad Zuse (Evolutionssprung, 1978)
```

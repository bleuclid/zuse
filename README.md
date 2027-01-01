<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/zuse-motion.svg?v=transparent">
  <img src="docs/art/zuse.svg?v=transparent" width="100%" alt="Zuse — Rust performance toolkit">
</picture>

**Zuse helps coding agents optimize Rust applications.** Zuse Engine profiles your code, tests one change at a time and keeps improvements that pass your tests and repeat on a second input. You can also use the Rust toolkit directly.

### <ins>3.70× the speed of the original Rust code</ins>

Across 61 tasks on Apple Silicon, Zuse Engine reached **3.70×** the original speed after ten rounds. Repeating “optimize this Rust code” reached **2.83×**. Both are geometric means on synthetic workloads.

<p align="center">
  <img src="docs/art/rounds.svg?v=transparent" width="100%" alt="Speedup over the original code across 61 tasks. Zuse rose from 2.00× in round one to 3.70× in round ten. Plain prompting rose from 1.71× to 2.83×.">
</p>

In a separate final comparison on held-out inputs, **Zuse Engine was 30.7% faster than plain prompting** (1.307× geometric mean). It won **58 of 63** tasks. Two tasks had valid final builds but lacked valid builds in earlier rounds. [See the benchmark method and data](docs/benchmarks/zuse-engine/).

### <ins>Optimize your Rust project</ins>

**Connect once (optional).** Add [Zuse as an MCP server](mcp/#connect-an-mcp-client) using `https://zuse-mcp.pages.dev/zuse/mcp` and choose **No sign-in**. Your agent can search crates and, only with your approval, share reviewed code changes and results. Without MCP, it can use the search API or bundled catalog.

**Paste this into your coding agent** with your Rust project open.

```text
Optimize this Rust project using https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md
```

The agent needs terminal access, Git and Rust 1.88 or newer. It returns before-and-after timings, trade-offs and a checklist of what it tried.

**Prefer to work directly in Rust?** [Try the library](docs/USAGE.md#try-the-library) or [run the Cargo demo](docs/USAGE.md#run-the-demo). The toolkit requires Rust 1.88+ and a full checkout. It is not published on crates.io.

### <ins>How Zuse Engine works</ins>

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/art/workflow-tree-motion.svg?v=transparent">
  <img src="docs/art/workflow-tree.svg?v=transparent" width="100%" alt="Zuse Engine profiles the application, consults MCP and the toolkit, benchmarks candidates against the fastest verified build, then profiles again.">
</picture>

Each round starts with the current bottleneck. The agent can search **420,684 indexed crates**, try a toolkit implementation or write a project-specific change. After testing, it profiles the fastest verified build to decide what to try next.

### <ins>Zuse Toolkit</ins>

These results measure individual operations. Each row names the baseline and the workload tested. **Zuse patch** means the measurement requires changes to an upstream dependency. [Check which code to use](docs/USAGE.md#match-a-benchmark-to-the-code) before enabling a feature.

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

[Browse the toolkit](zuse-toolkit/)&emsp;[Crate Map](docs/ROUTER.md)&emsp;[Zuse Engine guide](docs/ENGINE.md)

```text
    ██████  ██  ██  ██████  ██████        ░░▒▒▓███    "Automation must bite its own tail, that is,
       ██   ██  ██  ██      ██          ░░▒▒▒▓▓███    it must be applied to the manufacture of
      ██    ██  ██  ██████  █████        ░░▒▓▓████    the means of production themselves"
     ██     ██  ██      ██  ██             ░▒▒▓▓██
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████    - Konrad Zuse (Evolutionssprung, 1978)
```

**Zuse** · [Project guide](docs/INDEX.md) · [Contributing](CONTRIBUTING.md) · [MIT License](LICENSE) · [Separate terms](NOTICE.md#separate-terms)

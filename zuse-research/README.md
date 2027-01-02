# Zuse Research

[Try the library](../docs/USAGE.md#try-the-library) · [Check the benchmark method](../docs/BASELINES.md) · [Find a workload](../docs/ROUTER.md)

Zuse Research collects the algorithms we developed, the optimizations we found in existing Rust crates and the benchmarks we used to evaluate them. We also list third-party alternatives for comparison.

Open a module for setup instructions. See [zmap](zmap/) for the optional string aggregation backend. **Zuse patch** means the benchmark used modified upstream code. The ztext, zglob and ztoken results require separate patches even if you enable the Cargo features with those names. The typed JSON patches ship with `zjson-parse`.

**Origin** distinguishes Zuse code and patches from standard tools and third-party crates. Some measurements used previously compiled binaries. Speedups apply to individual workloads and cannot be multiplied together.

<p>
<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../docs/art/build-motion.svg?v=grid">
  <img src="../docs/art/build.svg?v=grid" width="100%" align="middle" alt="Build">
</picture>
</p>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zbuild](zbuild/) | Cargo | **1.220×** | Cargo release defaults, nom_parse | Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable. |

<p>
<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../docs/art/algorithms-motion.svg?v=grid">
  <img src="../docs/art/algorithms.svg?v=grid" width="100%" align="middle" alt="Algorithms">
</picture>
</p>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsort](zsort/) | Zuse | **6.22–6.23×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [Routed byte sort](../docs/benchmarks/routing/) | Zuse | **3.909–3.954×** | voracious_radix_sort 2.1.12 | Sort 83-byte rows with repeated runs of 11 equal bytes. The router kept the control for 12-byte rows. |
| [zstats](zstats/) | Zuse | **1.119–1.144× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [zstats](zstats/#when-counting-wins) | Zuse | **13.45–13.77× · 128 narrow-range ranks on Mac** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [ztext](ztext/) | Zuse patch | **3.227×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [Routed UTF-8 validation](../docs/benchmarks/routing/) | Zuse | **1.324–1.383×** | smoothutf8 0.2.3 | Check short ASCII fields for validity. The router kept smoothutf8 for Chinese text. |
| [Routed literal search](../docs/benchmarks/routing/) | Zuse | **1.144–1.157×** | daachorse 5.1.0 | Reuse 16 patterns across short records when only a yes or no is needed. |
| [zio](zio/) | Zuse | **1.98–2.03× vs Rust, 1.06× vs bstr** | Rust BufRead::read_until and bstr 1.14.0 on five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

<p>
<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../docs/art/crates-motion.svg?v=grid">
  <img src="../docs/art/crates.svg?v=grid" width="100%" align="middle" alt="Crates">
</picture>
</p>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zpeg](zpeg/) | Zuse patch | **1.38–1.42× JSON, 1.266–1.269× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [zjson](zjson/) | Zuse patch + API | **1.333–1.339× typed, 1.500–1.514× dynamic** | serde_json 1.0.157, 100 issues or nine documents | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [zglob](zglob/) | Zuse patch | **4.55–4.60×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [zunicode](zunicode/) | Zuse patch | **2.478× NFC, 2.546× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [ztoken](ztoken/) | Zuse + upstream | **3.396–3.402× BERT, 2.773–2.776× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Use for repeated WordPiece ID batches without offsets. Keep legacy punctuation off as tested. Enabling it can change IDs for 142 characters compared with 1.0.0. |
| [zminiz](zminiz/) | Zuse patch | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Use for many level 1 streams. Switching compression levels can increase active memory. |
| [zembed](zembed/) | Zuse patch | **1.371× short prose, 1.483× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |
| [hashbrown](hashbrown/) | Third-party | **2.42–3.10×** | Rust HashMap::entry with owned strings on repeated keys | Use entry_ref when counting recurring string keys in an owned map. Compare a borrowed Rust lookup before adding a dependency. |
| [zstd](zstd/) | Third-party | **3.46–3.50× · full-frame decoding** | zstd 0.14.5 vs ruzstd 0.9.1 on five identical Zstandard frames, Apple Silicon | Test zstd when decoding many small Zstandard frames and native dependencies are acceptable. Keep ruzstd when pure Rust is required. |

<p>
<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="../docs/art/systems-motion.svg?v=grid">
  <img src="../docs/art/systems.svg?v=grid" width="100%" align="middle" alt="Systems">
</picture>
</p>

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsystem](zsystem/) | Zuse | **1.329× full allocation, 3.354–3.371× record reuse** | Stock Rust with fresh strings and owned map keys per lookup on Apple Silicon | Reuse field buffers and count recurring keys when formatting many short records. |
| [mimalloc](mimalloc/) | Third-party | **3.74× on warm file serving** | Rust System vs mimalloc 0.1.52 on Linux, 30.02 → 8.03 ms | Test for frequent large response allocations. Peak memory rose about 68% in this test (11,196 to 18,806 KiB). |
| [bytes](bytes/) | Third-party | **2.91–3.14×** | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [zweb](zweb/) | Zuse integration | **1.525× combined, 1.462× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [zasync](zasync/) | Zuse integration | **14.07 → 1.26 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Use a bounded worker when CPU work stalls a Tokio event loop. Throughput fell 1.63% in this test. |

```text
    ██████  ██  ██  ██████  ██████        ░░▒▒▓███    "Automation must bite its own tail, that is,
       ██   ██  ██  ██      ██          ░░▒▒▒▓▓███    it must be applied to the manufacture of
      ██    ██  ██  ██████  █████        ░░▒▓▓████    the means of production themselves"
     ██     ██  ██      ██  ██             ░▒▒▓▓██
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████    - Konrad Zuse (Evolutionssprung, 1978)
```

![Crates](../../art/crates.svg)

# zglob · Glob matching

**Zuse patch** · [Apply the patches](../../docs/VERIFY.md#dependency-patches) to glob in the order described below.

**4.55–4.60×** · glob 0.3.4, mixed patterns on real paths

**When to use it**

Match many existing paths against glob patterns. The measured gain excludes directory traversal.

The glob 0.3.4 changes skip unnecessary recursive candidate matches and stop early when a terminal star can consume the remainder.

Apply 01-match.patch then 02-terminal.patch. The matcher passed 83,951,733 comparisons. Verify Windows separators, leading dots and traversal before adoption.

```text
░░▒▒▓▓██    ZGLOB
```

[Benchmark details](../../docs/samples/selected-six-final/#component-measurements)

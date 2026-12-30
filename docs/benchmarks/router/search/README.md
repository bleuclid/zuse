# Repeated literal search

Construct the finder once per batch. Check the returned byte positions and test misses, early hits and long common prefixes.

## One literal across 2,048 lines

**memmem::Finder per batch** against Rust str::find.

4.38–8.23× vs str::find on warm lines from four files. Count setup. Some lines repeat. Per-row memmem::find lost on two files.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

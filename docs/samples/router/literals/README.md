# Fixed path checks and separator semantics

Test the literal operation against the original matcher on the same paths. Check case, separators, hidden files and non-UTF-8 paths before replacing a glob.

## One .rs suffix rule

**Rust ends_with** against globset 0.4.22.

14.67–15.56× for a fixed suffix. Fixed case-sensitive suffix only. Wildcards must span separators.

## Single fixed substring

**Rust contains** against globset 0.4.22.

9.48–11.66× for the literal src/ anywhere in a path. Only when both stars can cross separators. No general glob syntax.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

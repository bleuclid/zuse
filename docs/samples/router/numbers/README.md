# Decimal integer output into a reused String

Format the same integers into a reused string. Keep separators, decimal representation and output length identical. Test the digit lengths your application actually sees.

## Decimal samples into a reused String

**itoa** against Rust write! and lexical-write-integer.

2.48–2.70× vs write! and 1.57–1.63× vs lexical-write-integer on 14,194 elapsed times. Includes checked UTF-8 for lexical. Check a byte sink separately.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

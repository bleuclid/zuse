# Stable page selection on read-only u64 keys

The control checks every selected index against a stable full sort. Include allocations and use the original position to break ties. Test the first and last pages as well as the middle.

## First 50 of 50,000 u64 keys

**itertools k_smallest_relaxed** against Rust select_nth_unstable and prefix sort.

1.78–2.02× across two seeds and two key distributions. Break ties with the original index. Test deeper offsets.

## Offset 45,000 of 50,000

**Rust two-boundary selection or zsort** against itertools 0.14.0 reverse-tail selection.

zsort reached 2.42–2.52× for 50 keys. Rust two-boundary selection remained competitive.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

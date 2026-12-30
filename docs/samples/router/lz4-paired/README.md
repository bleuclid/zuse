# LZ4 block decoding with two released crates

Use equivalent raw blocks, check the decoded bytes and reuse both output buffers. Frame decoding and streaming need separate measurements.

## Warm raw LZ4 blocks

**lz4 1.28.1 if native code is allowed** against lz4_flex 0.11.7.

1.13–1.30× for 128-byte and 4 KiB raw blocks with reusable output. The Zuse zlz4 feature re-exports lz4_flex only. Test invalid input and size limits.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

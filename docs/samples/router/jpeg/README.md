# JPEG to owned RGBA8

Check the exact output dimensions, RGBA bytes and limits. Include noisy images as well as smooth tiles. Keep the existing decoder when orientation, color handling or metadata differ.

## JPEG to owned RGBA8

**zune-jpeg 0.5.17 with direct RGBA output** against image 0.25.10.

1.21–1.24× vs image 0.25.10 on synthetic 256–257 × 193 tiles. Both use the same decoder. Grain reached 1.02–1.03×. Test real photos and color conversion.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

# Standard padded Base64, preallocated byte slices

Reuse output storage on both sides. Include allocation in a separate trial if the caller needs a fresh buffer.

## Padded Base64

**base64-simd** against base64 0.23.1.

2.92–2.99× vs base64 0.23.1 on 1, 4 and 64 KiB inputs. Standard alphabet and reused output slices. Check actual sizes.

## Padded Base64

**base64-simd** against base64 0.23.1.

2.27–2.31× vs base64 0.23.1 for 1, 4 and 64 KiB outputs. Verify errors, capacity and padding rules. Streaming was untested.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

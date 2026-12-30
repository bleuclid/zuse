# UTF-8 validation

Compare validation over equivalent byte slices. Include invalid inputs and preserve the error position if the caller uses it.

## UTF-8 validation on warm files

**simdutf8 compat** against Rust str::from_utf8.

3.21–4.62× vs str::from_utf8 on three files of 6–60 KB. Check error types and actual invalid input frequency.

## 32-byte UTF-8 validation

**Keep Rust str::from_utf8** for these short fields.

simdutf8 compat reached 0.857–0.971× the Rust baseline. Rust also won when the first byte of a 64 KiB buffer was invalid.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

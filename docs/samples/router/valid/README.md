# UTF-8 validity for independent byte fields

A boolean validator only answers whether a field is valid. Keep the original error reporting path if the caller needs the first invalid byte.

## Boolean UTF-8 checks on short path fields

**smoothutf8 verify** against simdutf8 0.1.5 compat.

2.50–3.41× vs simdutf8 compat on path and filename bytes. Only 0.49–0.51× on 64-byte multilingual text. Skip validation for existing Rust strings.

[Crate Map](../../../ROUTER.md) · [Measurement scope](../../../BASELINES.md)

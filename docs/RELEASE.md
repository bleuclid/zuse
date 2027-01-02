# Zuse 0.1.0-alpha.3 · Source preview

Use the complete Git checkout. The root package depends on local crates and has registry publication disabled. The [MIT License](../LICENSE) covers Zuse’s original code and documentation. Review the [separate terms and upstream notices](../NOTICE.md) before redistribution.

## Start with your workload

- **Developers** can [run the demo](USAGE.md#run-the-demo) or [choose an operation](ROUTER.md). Use the smallest feature that passes your application's tests.
- **Agents** should [connect Zuse MCP](../mcp/#connect-an-mcp-client) and follow [OPTIMIZE.md](../OPTIMIZE.md). Verify the connection or confirm offline mode, measure a baseline and check improvements on a separate input. Keep the existing implementation when a result is inconclusive.
- **Maintainers** can [verify the checkout](VERIFY.md) and review the [benchmark records](benchmarks/zuse-engine/). The scanner reads project files locally. Running tests and tuning executes project code.

## Zuse Engine

The [agent guide](../OPTIMIZE.md) describes the optimization loop. A single [MCP connection](../mcp/#connect-an-mcp-client) supports public crate searches and [reviewed contributions](FEEDBACK.md). Connecting does not grant permission to send code. The [engine comparison](benchmarks/zuse-engine/) measures program runtime after ten rounds.

## Zuse Research

The scanner supports operation filters and compact summaries. The build-time selector confirms a candidate before selecting it. The source bundle includes the local map, byte-line and JSON backends. The optional [zsystem](../zuse-research/zsystem/) feature supports record reuse and repeated key counts.

## Limits

- Check latency and throughput together when changing HTTP handlers.
- Test tokenizer punctuation and offsets against your current model. Keep stock serde_json on integer-heavy input unless measurements justify changing it.
- A full application benchmark requires private fixtures. The repository includes saved results and validation scripts. The performance review identifies measurements made with previously compiled binaries.

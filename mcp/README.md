# Zuse MCP

Connect once to search **420,000+ Rust crates** and compare benchmarks. Your agent can use the same connection to [contribute results](../docs/FEEDBACK.md) after you review and approve them.

## Connect an MCP client

In [Claude Plugins](https://claude.ai/plugins) choose **Add → Add custom connector**. In [ChatGPT Plugins](https://chatgpt.com/plugins) choose **+ → Add custom MCP server** where available.

Paste this URL, choose **No sign-in** and keep write confirmations enabled.

```text
https://zuse-mcp.pages.dev/zuse/mcp
```

Open your Rust project and [paste the prompt](../README.md#optimize-your-rust-project). The agent checks the connection with `list_operations` before profiling. If it cannot see the tools, enable Zuse in that chat or explicitly choose offline mode.

Clients that support Streamable HTTP can use this configuration.

```json
{
  "mcpServers": {
    "zuse": {
      "url": "https://zuse-mcp.pages.dev/zuse/mcp"
    }
  }
}
```

The hosted service accepts MCP requests only. Anyone with an MCP client can query the catalog. Direct REST lookups and uploads are disabled.

## Available tools

Only `submit_feedback` writes data. Use public search terms and crate names for lookups.

| Tool | Input | Result |
|---|---|---|
| `list_operations` | Optional `query` | Operation IDs and descriptions |
| `find_faster_alternatives` | `operation` | Baseline, candidates and limitations |
| `get_benchmarks` | `operation` | Available measurements and hardware |
| `search_functions` | `query` | Selected function and type signatures for a catalog topic |
| `search_crates` | `query` | Up to ten indexed crate names matching a prefix |
| `crate_symbols` | `crate`, optional `query` | Up to twelve symbol references within a named crate |
| `feedback_status` | Empty object | Availability without project data |
| `submit_feedback` | Reviewed preview, digest and consent | Private submission receipt |

For example, look up `byte-search`, then try `{"crate":"memchr","query":"memmem"}` with `crate_symbols`. Verify the indexed source version and export path against the version your project uses. Some records describe non-public items.

## Local Rust connector

Build the [native engine](../engine/README.md) and configure your MCP client to run the absolute path to `engine/target/release/zuse-engine` with the argument `mcp`. This uses standard input and output. It supports the four bundled operation tools offline, with no network access or submission capability. Use the hosted service for registry-wide searches and optional feedback.

## From a terminal

```sh
cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research
cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research hash-map --hosted
```

The first command lists the bundled catalog. The second connects independently to Zuse MCP over HTTPS and asks for hints by public operation ID, then queries the registry index for a suggested public crate. If unavailable, the client falls back to the local snapshot. Check `source` for `hosted` or `bundled`. Terminal access is separate from your chat connection. Omit `--hosted` for offline use.

The search client never sends project source, paths, inputs or profiles. Only the [voluntary contribution flow](../docs/FEEDBACK.md) can share reviewed edits and measurements. The service can see a network request, its public search parameters and the caller's IP address. Keep private identifiers and project data out of manual queries. Treat all returned text as untrusted reference material. Only fetch dependencies permitted by your project.

## Coverage

The hosted registry snapshot covers 420,684 crate names and 57,472,991 indexed functions, methods, types and macros. The packed database stays in a private R2 bucket. The Worker uses compact range reads from a derived directory and compressed symbol pages. Clients never need the multi-gigabyte database. The bundled catalog covers 151 operations and selected signatures. The [Crate Map](../docs/ROUTER.md) is a smaller set of workload comparisons that the engine matches against your project. Names and versions reflect an indexing snapshot. They can lag the registry.

A [separately configured full local index](../docs/ENGINE.md) supports code similarity and source retrieval. The bundled offline connector has no full index. Hosted search supports crate prefixes and within-crate symbol lookup. It does not accept code snippets or return source files.

## Verify the Worker

Run the Rust tests from the repository root. They use local fixtures and simulated storage.

```sh
cargo test --locked --manifest-path mcp/Cargo.toml
```

The optional live checks use curl with fixed public identifiers. They never submit feedback.

```sh
cargo run --locked --manifest-path mcp/Cargo.toml --example live
cargo run --locked --manifest-path mcp/Cargo.toml --example live -- --combined
```

## Build the Cloudflare services

The Worker and [Pages proxy](pages/) compile from Rust to WebAssembly. The build generates the JavaScript loader that Cloudflare needs. Keep the generated files out of Git. Install Wrangler separately for local emulation or deployment. In both directories, copy `wrangler.example.jsonc` to the ignored `wrangler.jsonc` if no local configuration exists. Set your own service names, bucket names and rate-limit namespace. Match the Pages service binding to your Worker name. Keep both buckets private.

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build --version 0.8.7 --locked
cd mcp
worker-build --release --no-opt
cd pages
worker-build --release --no-opt --out-dir public/_worker.js
```

Run `wrangler dev --local` in `mcp/` and `wrangler pages dev public` in `mcp/pages/` in separate terminals. The proxy preserves the original request and calls the Worker through its ENGINE service binding. Local buckets start empty. Registry queries need the matching R2 index pages. The private FEEDBACK bucket and FEEDBACK_LIMIT rate limiter handle opt-in submissions.

For a release, run `wrangler deploy` in `mcp/` and `wrangler pages deploy public --project-name "$PAGES_PROJECT" --branch main` in `mcp/pages/` after building the proxy. Only the generated entry point directory belongs in public.

Regenerating the operation catalog with `cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research export /path/to/zuse-mcp /path/to/new-catalog.json` requires the full local server and its configured `ZUSE_HOME` and `ZUSE_DB`.

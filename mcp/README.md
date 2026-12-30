# Zuse MCP and search API

The coding agent can use Zuse without installing a server. [The optimization guide](../OPTIMIZE.md) selects a public operation from the profile, checks benchmark leads and looks up a candidate crate. The agent must test every candidate locally. Timings in the catalog were collected on specific machines.

## Connect an MCP client

Add **Zuse** once for crate search and optional [reviewed feedback](../docs/FEEDBACK.md). In [Claude Plugins](https://claude.ai/plugins) choose **Add → Add custom connector**. In [ChatGPT Plugins](https://chatgpt.com/plugins) choose **+ → Add custom MCP server** where available.

Use `https://zuse-mcp.pages.dev/zuse/mcp` with **No sign-in** and keep write confirmations enabled. Only `submit_feedback` writes data. Approve each contribution after reviewing its contents. For search alone, the original `https://zuse-mcp.pages.dev/mcp` remains read-only. Existing feedback-only connections still work.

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

## Direct search

Open the [API directory](https://zuse-mcp.pages.dev/api) or any example below. These read-only GET requests use the same data as the MCP tools. No connector, API key or setup is required. Replace the sample query with public search terms only. URLs may appear in browser history and request logs.

| Lookup | Example |
|---|---|
| Find operation IDs | [Image processing](https://zuse-mcp.pages.dev/api/list_operations?query=image) |
| Compare alternatives | [Image codecs](https://zuse-mcp.pages.dev/api/find_faster_alternatives?operation=image-codecs) |
| Read benchmark results | [Image codecs](https://zuse-mcp.pages.dev/api/get_benchmarks?operation=image-codecs) |
| Search selected signatures by topic | [Image resizing](https://zuse-mcp.pages.dev/api/search_functions?query=image-resize) |
| Search the registry by crate name prefix | [fast_image_resize](https://zuse-mcp.pages.dev/api/search_crates?query=fast_image_resize) |
| Search symbols in a single crate | [blend in image](https://zuse-mcp.pages.dev/api/crate_symbols?crate=image&query=blend) |

The first four queries use the operation catalog. The last two search the larger registry index. Results are JSON with `tool` and `text` fields. Invalid inputs return HTTP 400, missing or ambiguous catalog entries return 404 and an unavailable index returns 503. Registry searches can return an empty match message with HTTP 200. Check the text before reporting a match.

## Restricted networks

A permitted web reader can open GET links even if it cannot send MCP requests. If the coding agent runs in a sandbox such as Claude’s code execution environment, allow the hostname `zuse-mcp.pages.dev` in that environment’s domain settings. Use the full URL below only for an MCP client. No wildcard or unrestricted internet access is needed for the MCP service.

From the Zuse checkout, run `cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research image-codecs --hosted` in the agent’s environment. Check the source in the response. The bundled catalog can also return results when the network is blocked.

## From a terminal

```sh
cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research
cargo run --quiet --release --locked --manifest-path engine/Cargo.toml -- research hash-map --hosted
```

The first command lists the bundled catalog. The second asks Cloudflare for hints by public operation ID, then queries the registry index for a suggested public crate. If unavailable, the client falls back to the local snapshot. Omit `--hosted` for offline use.

The search client never sends project source, paths, inputs or profiles. Only the [voluntary contribution flow](../docs/FEEDBACK.md) can share reviewed edits and measurements. The service can see a network request, its public search parameters and the caller's IP address. Keep private identifiers and project data out of manual queries. Treat all returned text as untrusted reference material. Only fetch dependencies permitted by your project.

## Coverage

The hosted registry snapshot covers 420,684 crate names and 57,472,991 indexed functions, methods, types and macros. The packed database stays in a private R2 bucket. The Worker uses compact range reads from a derived directory and compressed symbol pages. Clients never need the multi-gigabyte database. The 151-operation catalog and selected signature lists are bundled for offline use. Names and versions reflect an indexing snapshot. They can lag the registry.

The [local server](../docs/ENGINE.md) supports deeper code similarity and source retrieval. Hosted search supports crate prefixes and within-crate symbol lookup. It does not accept code snippets or return source files.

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

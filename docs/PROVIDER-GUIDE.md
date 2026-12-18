# Provider guide

> Last modified: 2026-12-18 | Base commit: `0e1f4e1`

English | [繁體中文](zh-tw/PROVIDER-GUIDE.md)

A provider is an ordinary crate that depends only on `spa-api` (plus its own parsing crates) and is linked into the program at compile time; runtime plugins are not supported.

## Adding a provider

1. Create `crates/providers/<name>`, depending on `spa-api`, `serde_json`, `url` and `log`.
2. Implement `spa_api::PluginProvider` (contract below). Provide a constructor that takes a base URL and an `Arc<dyn HttpTransport>` so tests can inject fixtures; `Default` uses the public endpoint and `UreqTransport`.
3. Add the crate to the workspace and to `spa-app/Cargo.toml`, then register it in `builtin_providers` in `spa-app/src/context.rs`. No other code needs changing; the program never branches on provider IDs. Duplicate IDs are rejected at startup.

## Contract

| Method | Requirements |
| --- | --- |
| `info` | Stable ID (matching `[a-z][a-z0-9-]{1,40}`), display name and home page |
| `environments` | Optional. Returns plugin loaders and release Minecraft versions, newest first; return `Ok(None)` when not supported. The program merges every platform's lists and caches them for six hours |
| `search` | Pages start at 0. Return `Err` on failure, never an empty success; an unsupported target environment may return an empty, finished page |
| `project` | Canonical stable ID, plain-text description, official page, `Access`, and an optional HTTPS icon |
| `releases` | Newest first; never fall back to incompatible versions. Each release needs an immutable release ID, publish time, a safe JAR file name, a pinned download URL (`None` when only downloadable from a website), every published hash (`sha512`/`sha256`/`sha1`), declared game versions/loaders and dependencies |
| `release` | Returns only the requested version (by ID; also by the name in an official URL when the API supports it) |
| `resolve` | Matches the exact official HTTPS host and path pattern with `spa_api::http::has_host`, never substring matching |
| `identify_sha512` | Optional. Exact identification by file hash, returning the file whose hash matches |

### Compatibility

Return `Verified` only when the release data declares both the target Minecraft version and one of the instance's effective loaders; `Declared`/`Unknown` need the user's confirmation. This describes only the release data, not that it was actually run and tested. Do not guess stable channels.

### Dependencies

Dependencies are required, optional or incompatible. A dependency only available from a website uses `Dependency::named(None, None, name, external_url, required, false)`; dependency planning lists it for manual install and asks for confirmation. Required dependencies must never be skipped.

### Threads and files

Providers are called off the UI thread and may be shared by several threads. Providers must not write any files.

## Testing

- JSON parsing, paging, URL recognition and specific-version checks: use an in-memory `HttpTransport` fixture, following the tests in the existing provider crates.
- Program-level flows: use `spa-core/tests/common` (local HTTP server, JAR generator, fake provider) and `spa-app/tests/controller.rs` (headless Controller).

# Decision: Compact toolpath cache (`cache_gz`) (#5574)

- **Threshold (5,000 moves):** `OperationDto::cache` payloads with at most `5,000` moves stay inline in `cache` so small projects remain human-inspectable JSON and incur zero compression overhead; payloads above `5,000` moves are serialized to JSON, gzipped, and base64-encoded into `cache_gz` (mutually exclusive with `cache`).
- **Format (`gzip` + `base64`):** `cache_gz` stores standard RFC 1952 gzip wrapped in RFC 4648 base64 inside the existing `.camproj` JSON envelope rather than switching the whole project file to a binary container, keeping `cache_gz` an additive optional field that preserves backward compatibility for loading older files.
- **Own base64 codec:** Implemented a small strict RFC 4648 encoder/decoder directly in `crates/app/src/project/cache_codec.rs` instead of adding a new `base64` crate dependency to the workspace.
- **`flate2` features:** Added `flate2 = { version = "1", default-features = false, features = ["rust_backend"] }` to `crates/app/Cargo.toml`, matching `crates/kernel/Cargo.toml` so `Cargo.lock` gains no new package and no C zlib build dependency is introduced.

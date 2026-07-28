# Contributing

Thanks for looking at phantomdep.

## Setup

```bash
git clone https://github.com/jay-tank/phantomdep.git
cd phantomdep
cargo test
cargo run -- examples/requirements.txt
```

Rust 1.70+.

## Design notes

- The **core is pure and offline-testable**: manifest parsing (`manifest.rs`), typosquat
  distance (`typosquat.rs`), and classification (`scan.rs`) are unit-tested against a
  **mock registry** — no network in tests. The real HTTP check lives behind the
  `Registry` trait in `registry.rs`.
- To add an **ecosystem**, add a parser in `manifest.rs`, a registry URL in `registry.rs`,
  and a popular-name list in `typosquat.rs` — then a test. The rest of the pipeline is
  ecosystem-agnostic.
- Keep dependencies minimal (`ureq`, `serde`, `serde_json`) — a lean single binary is the
  point.
- The tool is read-only: it inspects manifests and queries registries; it never installs
  or modifies anything.

## Good first issues

- Concurrent registry lookups.
- Go modules (`go.mod`) and crates (`Cargo.toml`) support.
- Scan import statements in source, not just manifests.

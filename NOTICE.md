# NOTICE

SymbIoT — an offline circuit and embedded-system simulator.
Copyright (C) 2026 SymbIoT contributors.

SymbIoT is dual-licensed under either of

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT License (`LICENSE-MIT`)

at your option. Contributions are accepted under the same terms.

## Runtime dependencies

Rust crates and npm packages keep their own licences. The resolved list is in
`Cargo.lock` and `apps/symbiot-tauri/package-lock.json`; the npm side is
enumerated in `apps/symbiot-tauri/package.json`.

Direct Rust dependencies at the time of writing:

- `serde` — MIT OR Apache-2.0
- `tauri` — MIT OR Apache-2.0
- `tauri-plugin-opener` — MIT OR Apache-2.0

## Re-checking this list

```powershell
cargo install cargo-license   # once
cargo license
```

```powershell
cd apps/symbiot-tauri
npx license-checker --summary
```

Run both when a dependency is added. A dependency under GPL-2.0-only, AGPL, or a
proprietary licence does not belong in this tree.

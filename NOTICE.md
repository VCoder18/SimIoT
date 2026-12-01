# NOTICE

SymbIoT — an offline circuit and embedded-system simulator.
Copyright (C) 2026 SymbIoT contributors.

This program is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. See `LICENSE`.

## Code derived from other projects

No third-party source code is included yet. The table records the terms that
apply when it is, so provenance is never reconstructed from memory.

| Project | Licence | Status | Obligation |
|---|---|---|---|
| CircuitJS1 — Paul Falstad, Iain Sharp | GPL-2.0-or-later (per-file header) | Planned: solver algorithms and companion models | Derived files stay GPL-3.0-or-later and keep the original copyright notice. |
| avr8js — Uri Shaked / Wokwi | MIT | Planned: AVR core semantics and test fixtures | Retain the MIT notice in derived files. MIT permits the derivative to be GPL-3.0. |
| wokwi-elements — Wokwi | MIT | Optional: board and component visuals | Retain the MIT notice. |

## Reference only — no code included

| Project | Licence | Reason |
|---|---|---|
| Velxio | AGPL-3.0 | Combining AGPL-3.0 code would force this project to AGPL-3.0. Used for architecture study only: no code is copied, translated, or paraphrased into source. |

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

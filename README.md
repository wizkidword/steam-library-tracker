# Steam Library Tracker

Local Windows desktop app for tracking Steam wishlist deals, owned library, unplayed games, achievements, stats, and snapshot history. It also supports searching the public Steam catalog and comparing current storefront offers through the same price-offer UI used for wishlist deals.

## Repository layout

- `src/` — React desktop UI, including library, wishlist, history, and catalog-search views.
- `src-tauri/` — Tauri/Rust backend, local SQLite storage, Steam and IsThereAnyDeal providers, and native packaging configuration.
- `docs/setup.md` — first-run credential and profile setup.
- `docs/superpowers/` — product specification and implementation plan.

## Development

```powershell
npm install
npm run tauri dev
```

## Tests

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
```

For a clean frontend verification run:

```powershell
npm test
npm run build
```

## Build

```powershell
npm run tauri build
```

The generated installer artifacts are intentionally ignored; source, lockfiles, configuration, tests, and package metadata are tracked for reproducible analysis and builds.

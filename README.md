<h1 align="center">
<img src="https://raw.githubusercontent.com/xtop-cli/web/main/public/img/logo.png" width="100px" alt="Xtop logo" />Api</h1>

Shared API crates for the xtop ecosystem. These are the author-facing
contracts for plugins, widgets, effects and extensions; the `xtop` kernel is
self-contained and no longer consumes them, keeping internal copies of the
same model, render contract and addon protocol.

## Workspace

```
crates/
  plugin-api      -> xtop-plugin-api
  widget-api      -> xtop-widget-api
  effect-api      -> xtop-effect-api
  extension-api   -> xtop-extension-api
```

## Crates

| Crate | Package | Purpose |
|---|---|---|
| `plugin-api` | `xtop-plugin-api` | Plugin protocol: manifest, capabilities, errors, lifecycle events; the shared data model (system snapshots, `AlertThresholds`, ...) |
| `widget-api` | `xtop-widget-api` | Widget renderer contract: read-only `WidgetState`, renderer registration, and the canonical glyph/style mappings (`to_color`, `border_for`, `marker_for`) |
| `effect-api` | `xtop-effect-api` | Effect contract: stateful frame effects over the rendered ratatui buffer (`Effect`, `EffectManifest`) |
| `extension-api` | `xtop-extension-api` | Extension protocol: hooks around config, layout, theme and render pipeline |

The addon runtime protocol is no longer an `api` crate. The kernel owns its
manifest, kinds, protocols and process/effect types internally under
`xtop/src/core/addons/contract`. WASM widget guests use
`xtop-wasm-contract` from the `plugins` repository; the kernel talks to the
external `xtop-wasm-host` helper over that JSON-lines wire contract.

## Documentation

Detailed, code-grounded guides live in [`docs/`](docs/):

- [`docs/architecture.md`](docs/architecture.md) — workspace layout, crate dependency graph, DR-1..DR-5 ownership, ecosystem consumption and the temporary path-dep pattern
- [`docs/data-model.md`](docs/data-model.md) — every `model::*` struct, what the kernel provider populates, snapshot lifecycle, the Docker removal, the `AlertThresholds` serde contract
- [`docs/plugin-contract.md`](docs/plugin-contract.md) — `Plugin`, `PluginManifest`, `PluginContext` capability enforcement, `HostState`, `PluginError`, `SystemDataProvider`, step-by-step plugin authoring
- [`docs/widget-contract.md`](docs/widget-contract.md) — `WidgetState`, `WidgetRenderer`/`WidgetRegistration`, glyph enums + canonical helpers, pack rules
- [`docs/extension-contract.md`](docs/extension-contract.md) — `Extension`, `ExtensionHost`, `ExtensionContext`, server-style model
- [`docs/effect-contract.md`](docs/effect-contract.md) — `Effect`/`EffectManifest` and the host contract
- [`docs/changes.md`](docs/changes.md) — decision log (DR-1..DR-7, D1..D8) and breaking changes for consumers

## Publication and consumption

The four `0.1.1` author contracts are published on crates.io:
`xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api` and
`xtop-extension-api`. The `xtop` kernel does not link any of them; it keeps
internal copies under `xtop/src/core/{plugin_contract,render,addons/contract}`.
There is no `xtop-addon-api` crate to publish, and the runtime addon
protocol is not part of this workspace. The kernel package `xtop-cli 0.1.2`
(branch `release/v0.1.2`) is published on crates.io (2026-12-11);
`release/v0.1.1` is its historical base. The kernel remains self-contained:
it links none of these four crates.

Consumers:

- `widgets` and `plugins` use `xtop-plugin-api`/`xtop-widget-api` `0.1.1`
  from crates.io.
- `extensions` uses `xtop-extension-api` `0.1.1` from crates.io.
- `effects` currently consumes `xtop-effect-api` through a floating git
  dependency; the published `0.1.1` crate is available for pinning.
- `layouts` has no api dependency; the kernel owns the layout model and
  loader.

## Local CI

Run from the repo root:

```
./scripts/ci.sh            # run every stage
./scripts/ci.sh fmt        # run one stage: fmt | clippy | check | test
```

Local only: this repo keeps no GitHub workflows.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

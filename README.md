<h1 align="center">
<img src="https://raw.githubusercontent.com/xtop-cli/web/main/public/img/logo.png" width="100px" alt="Xtop logo" />Api</h1>

Contracts for the xtop ecosystem. Two protocol-only crates (`xtop-addon-api`
and `xtop-layer-api`, `0.0.1`) are linked by the xtop kernel; the four older
author SDKs remain at `0.1.1` as legacy.

## Workspace

```
crates/
  addon-api       -> xtop-addon-api  0.0.1  (protocol: model, addons, widget wire, effects)
  layer-api       -> xtop-layer-api  0.0.1  (protocol: layers, scenes, provider bridge)
  plugin-api      -> xtop-plugin-api 0.1.1  (legacy author SDK)
  widget-api      -> xtop-widget-api 0.1.1  (legacy author SDK)
  effect-api      -> xtop-effect-api 0.1.1  (legacy author SDK)
  extension-api   -> xtop-extension-api 0.1.1 (legacy author SDK)
```

## New protocol crates

| Crate | Purpose |
|---|---|
| `addon-api` | Shared serde data model (`SystemSnapshot`, processes, details, network packet/link counters), `AddonManifest`/`AddonKind`/`AddonProtocol`, `ProcessRequest`/`ProcessResponse`, `EffectFrame`/`EffectPatch`, widget wire (`State`, `DrawList`, `Op`, `Request`, `Response`, ...). No host traits or renderer interfaces. |
| `layer-api` | `LayerManifest` (`xtop-layer.json`), `LayerRequest`/`LayerResponse`, `LayerDescription`, scene tree (`Split`, `Panel`, `Text`, `Gauge`, `Bar`, `Sparkline`, `Chart`, `Table`, `ProcessTable`, `Widget`, `Draw`), actions/config/state/theme, generic runtime-provider bridge (`ProviderRequest`/`ProviderResponse`, `GuestRuntime`, `GuestDescriptor`). Depends on `addon-api` for the model. |

Both protocol crates are published on crates.io at `0.0.1` (2026-12-30),
in dependency order: `xtop-addon-api` then `xtop-layer-api`.

## Legacy crates

`xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api` and
`xtop-extension-api` stay at `0.1.1` and are not kernel dependencies. The
xtop kernel keeps only its internal host/render interfaces
(`core/plugins/runtime`, `core/pack`) and no copies of the public protocols.

## Documentation

- [docs/architecture.md](docs/architecture.md) — workspace, dependency graph, consumption and publication state
- [docs/addon-contract.md](docs/addon-contract.md) — `xtop-addon-api` protocol surface
- [docs/layer-contract.md](docs/layer-contract.md) — `xtop-layer-api` manifest, scene/Draw, provider bridge
- [docs/data-model.md](docs/data-model.md), [docs/plugin-contract.md](docs/plugin-contract.md), [docs/widget-contract.md](docs/widget-contract.md), [docs/extension-contract.md](docs/extension-contract.md), [docs/effect-contract.md](docs/effect-contract.md) — legacy `0.1.1` guides
- [docs/changes.md](docs/changes.md) — decision log and breaking changes

## Local CI

```
./scripts/ci.sh            # run every stage
./scripts/ci.sh fmt        # run one stage: fmt | clippy | check | test
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Third-party addons and layers
created outside the official repositories are independent works that speak
the documented JSON protocols or depend on these crates and may choose their
own license; they are not bound by GPL-3.0-or-later.

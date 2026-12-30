# api — architecture

The `api` repository hosts the contracts of the xtop ecosystem. Today it has
two protocol-only crates linked by the kernel and four older author SDKs
kept as legacy:

| Crate | Package | Version | Role |
|---|---|---|---|
| `addon-api` | `xtop-addon-api` | `0.0.1` | shared serde model, addon manifest/kinds/protocols, `process_json_v1` requests, effect frames, widget wire (`widget::*`); linked by the kernel |
| `layer-api` | `xtop-layer-api` | `0.0.1` | layer manifest, scene + `Draw`, actions/config/state schemas, layer requests/responses, runtime-provider bridge; depends on `xtop-addon-api`; linked by the kernel |
| `plugin-api` | `xtop-plugin-api` | `0.1.1` | legacy native author contract (traits/model) |
| `widget-api` | `xtop-widget-api` | `0.1.1` | legacy widget renderer contract |
| `effect-api` | `xtop-effect-api` | `0.1.1` | legacy effect trait contract |
| `extension-api` | `xtop-extension-api` | `0.1.1` | legacy server-extension contract |

The four legacy crates are frozen at `0.1.1`: they are not kernel
dependencies, receive no new versions, and remain available for external
authors. The kernel links both new APIs always; extension points (layers,
addons, providers) are installed at runtime with CLI commands.

## Workspace layout

```
api/
  Cargo.toml              workspace root
  crates/
    addon-api/            xtop-addon-api  0.0.1 (protocol only)
    layer-api/            xtop-layer-api  0.0.1 (protocol only; depends on addon-api)
    plugin-api/           xtop-plugin-api 0.1.1 (legacy)
    widget-api/           xtop-widget-api 0.1.1 (legacy)
    effect-api/           xtop-effect-api 0.1.1 (legacy)
    extension-api/        xtop-extension-api 0.1.1 (legacy)
  scripts/ci.sh           fmt | clippy | check | test
```

## Dependency graph

```
xtop-addon-api -> serde, serde_json
xtop-layer-api -> serde, serde_json, xtop-addon-api (path in workspace)

legacy (unchanged):
xtop-plugin-api -> ratatui, serde
xtop-widget-api -> ratatui, serde, xtop-plugin-api
xtop-effect-api -> ratatui
xtop-extension-api -> nothing
```

`xtop-addon-api` owns the shared data model with serde/default derives and
the addon/effect/widget wire formats. `xtop-layer-api` extends it with the
layer protocol and the generic runtime-provider bridge; it also reuses the
widget draw ops for `Draw` nodes. No crate depends on the kernel.

## Kernel consumption

| Consumer | Contract edges |
|---|---|
| `xtop` (kernel, local `0.1.3`, published `0.1.2` predates this) | links `xtop-addon-api` and `xtop-layer-api` (`0.0.1`, path+version during local development); links no `wasmi`, no legacy crate |
| `xtop-layers/{net,dev,wasm}` | local layers depend on `xtop-addon-api`/`xtop-layer-api` (path in the local workspace) |
| `xtop-cli/plugins` | legacy crates use `xtop-plugin-api`/`xtop-widget-api` `0.1.1`; wasm guest SDK uses `xtop-wasm-contract` |
| `widgets`, `extensions`, `effects` | unchanged legacy consumers of the `0.1.1` contracts |

Temporary path dependencies or `[patch]` sections are development-only and
must be restored before committing/pushing. The new API crates are now
published at `0.0.1` on crates.io, so consumers can switch from local path
deps to the versioned crates in `api`.

## Publication state

- Legacy: the four `0.1.1` author crates were published previously.
- New: `xtop-addon-api 0.0.1` and `xtop-layer-api 0.0.1` were published on
  crates.io on 2026-12-30, in that dependency order. Next in the planned
  order when requested is `xtop-cli 0.1.3`.
- Kernel: `xtop-cli 0.1.2` is published; the local `0.1.3` release is not
  published.

## Local CI

```
./scripts/ci.sh          # fmt, clippy -D warnings, check, test
```

Docs: [addon-contract.md](addon-contract.md),
[layer-contract.md](layer-contract.md), legacy guides
[data-model.md](data-model.md), [plugin-contract.md](plugin-contract.md),
[widget-contract.md](widget-contract.md),
[extension-contract.md](extension-contract.md),
[effect-contract.md](effect-contract.md), [changes.md](changes.md).

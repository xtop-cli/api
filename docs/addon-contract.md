# Addon contract — `xtop-addon-api`

`xtop-addon-api` (`crates/addon-api`, version `0.0.1`) is the protocol-only
addon contract linked by the xtop kernel and consumed by independent
addon/layer authors. It contains no host traits, renderer interfaces or
native integration code: external addons/layers are native binaries or WASM
guests speaking the same JSON/serde wire types.

It owns:

- `model::*`: the shared serde data model (`SystemSnapshot`, `SystemInfo`,
  `CpuInfo`, `MemoryInfo`, `SwapInfo`, `DiskInfo`, `DiskIOInfo`,
  `DiskDetails`, `NetworkInfo` (including packet/error/drop/multicast/
  collision/MTU/link-speed counters), `NetworkDetails` (MAC, wireless,
  operational state/carrier/duplex), `ProcessInfo`, `ProcessDetails`,
  `RouteInfo`, `BatteryInfo`, `GpuInfo`, `SystemDetails`). Every struct
  derives `Debug, Clone, Default, Serialize, Deserialize` with
  `#[serde(default)]` for forward/backward compatibility.
- `AddonManifest` (`ADDON_SCHEMA = 1`), `AddonKind`
  (`plugin|effect|widget|layout|theme|extension`), `AddonProtocol`
  (`process_json_v1|data_v1|wasm_v1`) with `validate()`.
- `ProcessRequest` / `ProcessResponse`: one JSON object per line protocol for
  `process_json_v1` addons and generic guest requests.
- `EffectFrame`, `EffectCell`, `EffectColor`, `EffectPatch`: the effect
  `frame` wire contract (external-tagged snake_case colors).
- `widget::*`: the `wasm_v1` widget wire contract (`State`, `Snapshot`,
  `Manifest`, `DrawList`, `Op`, `Rect`, `Span`, `Dataset`, `Border`,
  `Align`, `Marker`, `Request`, `Response`, `ABI_VERSION = "1"`).

The four older author crates (`xtop-plugin-api`, `xtop-widget-api`,
`xtop-effect-api`, `xtop-extension-api`) remain at `0.1.1` as legacy SDKs
and are not kernel dependencies. The kernel's internal plugin host traits
and native pack render interface are kernel code, not public API surface.

## Licensing

The official `api` repositories and crates are GPL-3.0-or-later (Xscriptor
material; user contributions remain under the author-chosen license, see
`LICENSE`). Third-party addons that use the `xtop-addon-api` types or the
documented JSON protocols are independent works and may be licensed however
their authors choose; using the protocol or contract types does not require
GPL-3.0-or-later.

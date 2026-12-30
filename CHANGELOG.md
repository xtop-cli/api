# Changelog

## 2026-12-30

- Added protocol-only `xtop-addon-api` and `xtop-layer-api` at `0.0.1`:
  shared serde data model, addon manifests/protocols, process/effect/widget
  wire types, layer manifests/scenes/`Draw`, actions/config/state schemas,
  request/response and the generic runtime-provider bridge.
  `xtop-layer-api` depends on `xtop-addon-api`.
- Published `xtop-addon-api 0.0.1` and then `xtop-layer-api 0.0.1` on
  crates.io (2026-12-30).
- The kernel now links both new crates; the four `0.1.1` author crates
  remain unchanged as legacy SDKs.
## 2026-12-11

- Removed `xtop-addon-api` from the workspace. The runtime addon protocol
  now lives inside the kernel; the four author contracts
  (`xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api`,
  `xtop-extension-api`) remain at `0.1.1` and are not consumed by the
  kernel. No API version was changed or published in this pass.

## 2026-11-21

- Relicensed the repository under GPL-3.0-or-later.

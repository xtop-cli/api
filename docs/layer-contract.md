# Layer contract — `xtop-layer-api`

`xtop-layer-api` (`crates/layer-api`, version `0.0.1`) is the protocol-only
contract for xtop layers and runtime providers. It depends on
`xtop-addon-api` for the shared data model and contains no renderer or host
traits.

## Manifest (`xtop-layer.json`)

`LayerManifest` (`manifest_version = 1`, `kind = "layer"`) carries `name`,
`version`, `description`, `runtime` (`native` or `wasm`), `entry`,
`sdk_version`, `min_xtop_version`, `limits` (`render_timeout_ms`,
`describe_timeout_ms`, `command_timeout_ms`, `memory_mb`, `output_kb`,
`max_scene_nodes`, `max_draw_ops`), `provides` (e.g. `["wasm"]`), `commands`
(with per-command flags and subcommands for layered help), `actions` (id,
title, description, default keys, optional params), `config` schema
(`ConfigSchema` fields with kind/default/options), declared `state` fields
(`focus`, `selection`, `search`, `sort`, `fullscreen`) and optional
`guest_runtime` (`id`, `protocol = 1`, `extensions`, `magic_hex`).
`LayerManifest::validate()` checks schema, identity, entrypoint,
limits and duplicate command/action/config declarations.

## Requests, responses and description

`LayerRequest` is one line-delimited JSON request with protocol `version = 1`,
echo `id`, `kind = "layer"`, `layer`, `operation` (`describe`, `render`,
`command`, `shutdown`), `command`, `args`, `cwd`, `env`, `snapshot`
(`SystemSnapshot`), `state` (`LayerState`), `size` (`Size`), `config`
(JSON config object), `tick`, `unix_time`, `theme` (`LayerTheme` with
resolved background/foreground/accent/dim/palette), and `admin` metadata.
`LayerResponse` echoes `id` and may carry `exit_code`, `stdout`, `stderr`,
`error`, `scene`, `description` and an updated `state`.

`LayerDescription` is the `describe` result: identity, usage, commands,
actions, config schema and declared state fields.

## Scene and `Draw`

`Scene` (`version = 1`) wraps a `SceneNode` tree:

- `Split` (`SplitNode`: `direction`, children with `Size` = `fixed` /
  `percent` / `fill`, optional `min`/`max`);
- `Panel` (title, border, style, one content node);
- `Text` (styled spans using theme roles, alignment, wrapping);
- `Gauge`, `Bar`, `Sparkline`, `Chart` (datasets are the widget-wire
  primitive);
- `Table` (columns with sizes/alignment, rows/cells, selected row);
- `ProcessTable` (native process rows from the request snapshot by pid,
  selected pid, columns, sort, limit);
- `Widget` (embedded native/plugin widget by name with options);
- `Draw` (`DrawNode { version = 1, ops: Vec<widget::Op> }`): controlled
  escape with versioned widget-wire ops relative to the node rect, clipped
  and capped by the host, no ANSI or direct terminal access.

`SceneStyle` uses `ThemeColor` roles (`foreground`, `background`, `accent`,
`dim`, `indexed` palette slot) so layers follow the active xtop theme; raw
`Draw` ops use explicit RGB colors from the request theme. `Scene::validate`
enforces scene version, node caps and Draw op/version caps.

## Runtime-provider bridge

`ProviderRequest` / `ProviderResponse` are the generic JSON-line bridge
between the kernel and installed provider layers (`provides: ["wasm"]`,
`guest_runtime`). Operations: `detect`, `describe`, `execute`, `install_file`,
`download_install`, `install_source`, `name_from_path`, `prebuilt_resolve`,
`prebuilt_install`. `GuestDescriptor` carries `kind` (widget, plugin,
effect, extension, layer, command), `runtime`, `path`, optional `entry` and
manifest; `execute` forwards `method` and `params`. The kernel never links a
WASM engine: the `wasm` provider layer (repo `xtop-layers/wasm`) serves
guest requests. When no provider is available the kernel reports
`no runtime provider for 'wasm'; install one with 'xtop layer install wasm'`.

## Licensing

The official `api` repositories and crates are GPL-3.0-or-later (Xscriptor
material; user contributions remain under the author-chosen license, see
`LICENSE`). Third-party layers and runtime providers that implement
`xtop-layer-api` or the JSON-line protocol are independent works and may be
licensed however their authors choose; using the protocol or contract types
does not require GPL-3.0-or-later.

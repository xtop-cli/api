# Changelog

## 2026-12-11

- Removed `xtop-addon-api` from the workspace. The runtime addon protocol
  now lives inside the kernel; the four author contracts
  (`xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api`,
  `xtop-extension-api`) remain at `0.1.1` and are not consumed by the
  kernel. No API version was changed or published in this pass.

## 2026-11-21

- Relicensed the repository under GPL-3.0-or-later.

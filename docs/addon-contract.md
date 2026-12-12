# Runtime addon protocol

`xtop-addon-api` is no longer part of this workspace and is not published.
The runtime addon manifest, kinds, protocols, process request/response types
and effect frame patch live inside the kernel at
`xtop/src/core/addons/contract`.

The guest-facing widget contract is `xtop-wasm-contract` in the `plugins`
repository (`plugins/xtop-wasm-contract`). The external `xtop-wasm-host`
helper uses it to serve sandboxed WASM widgets over line-delimited JSON
(`manifest`, `render`, `shutdown`).

Authors target the runtime JSON protocol or the widget guest SDK
`xtop-wasm-guest`; there is no public addon-contract crate to link.

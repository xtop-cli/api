# Extension contract — `xtop-extension-api`

`xtop-extension-api` (`api/crates/extension-api/`) is the shared extension
protocol (DR-4). The contract describes **server-style** extensions:
long-running integrations (such as the standalone MCP server in
`xtop-extension-mcp`) that drive a host through an `ExtensionHost` view. The
kernel does not link this crate or host server-style extensions; runtime
extension addons execute `process_json_v1` actions instead.

The crate is deliberately minimal and standalone: it declares **zero
dependencies** and never depends on the kernel. Its crate doc anticipates
that extensions may also use `xtop-plugin-api` for the shared data model,
but no extension needs it yet, so no such dependency exists in the manifest.

Public surface (all re-exported at the root): `Extension`,
`ExtensionHost`, `ExtensionContext`, `ExtensionManifest`, `ExtensionError`.

## The model as it exists today — server-style

```rust
/// The core trait every extension must implement.
pub trait Extension: Debug + Send {
    fn manifest(&self) -> ExtensionManifest;

    /// Run one of the servers declared in the manifest until it ends.
    /// A host dispatches `<server>` style commands to this method.
    fn run_server(&mut self, server_id: &str, _ctx: &mut ExtensionContext)
        -> Result<(), ExtensionError> {
        Err(ExtensionError::Unknown(format!(
            "server '{server_id}' is not provided by this extension"
        )))
    }
}
```

Only `manifest` is required; `run_server` defaults to an `Unknown` error, so
an extension that declares a server must override it. A host that supports
server-style extensions dispatches the matching command into
`run_server("mcp", ...)`, which blocks for the lifetime of the server loop
(in MCP's case: a JSON-RPC 2.0 read-eval-print loop over stdio). The kernel
no longer ships an `xtop mcp` command or the `mcp-extension` feature.

`ExtensionManifest`:

```rust
pub struct ExtensionManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Server ids this extension can run (e.g. "mcp").
    pub servers: Vec<String>,
}
```

The `servers` vector is what a host would consult to discover which
`server_id` values the extension accepts; `run_server` is the entry point
for exactly those ids.

## What an extension may drive — `ExtensionHost` / `ExtensionContext`

A server-style host implements `ExtensionHost` over its live state and hands
extensions an `ExtensionContext` over it. The current kernel no longer
implements this host path; runtime extension addons are process actions.
Extensions act through the context — never on kernel types:

```rust
pub trait ExtensionHost {
    /// Advance the monitoring tick (also ticks hosted plugins).
    fn tick(&mut self);

    /// Execute a named action on a hosted plugin (`plugin_id`).
    /// Returns the plugin's JSON-ish string response.
    fn execute_plugin(&mut self, plugin_id: &str, action: &str, params: &str)
        -> Result<String, ExtensionError>;
}

pub struct ExtensionContext<'a> { /* wraps &'a mut dyn ExtensionHost */ }

impl<'a> ExtensionContext<'a> {
    pub fn new(host: &'a mut dyn ExtensionHost) -> Self;
    pub fn tick(&mut self);
    pub fn execute_plugin(&mut self, plugin_id: &str, action: &str, params: &str)
        -> Result<String, ExtensionError>;
}
```

Design intent, stated in the `ExtensionHost` docs: **plugins remain the unit
of domain behavior**; extensions act through them with `execute_plugin`
rather than re-implementing domain logic. The MCP extension follows this:
every MCP tool call maps onto a `(plugin_id, action, params)` tuple that is
executed against the hosted `samurai` plugin, after an optional `ctx.tick()`
to refresh data (`extensions/extensions/xtop-extension-mcp/src/lib.rs`).

The former kernel extension host mapped plugin errors to extension errors
with the same intent (`Recoverable`/`Fatal` one-to-one, `UnknownAction` as a
`Recoverable` message). That host was removed from the standard kernel;
runtime extension addons execute `process_json_v1` actions instead.

## `ExtensionError`

```rust
pub enum ExtensionError {
    Recoverable(String), // e.g. invalid params, resource busy
    Fatal(String),       // extension should be disabled
    Unknown(String),     // server or action not understood
}
```

`Display`: verbatim message for `Recoverable`, `FATAL: <msg>` for `Fatal`,
`unknown: <msg>` for `Unknown`. Implements `std::error::Error`. The MCP
server maps its own failures onto these variants (`Fatal` for stdio
read/write failures, `Recoverable` for malformed JSON-RPC).

## Honest scope note — hooks are future work

The crate doc describes two extension flavors: **hooks** that touch config,
theme, layout or rendering ("designed as they are needed") and **servers**.
Only the server flavor exists today: there is no hook trait, no hook
registration, and `ExtensionManifest` carries no hook metadata. The
hook-style surface will be added to this crate when a real host consumer
needs it — until then it stays out of the contract on purpose (no speculative
surface, same rule as decision D4 for effects).

## Implementing an extension

An extension implements `Extension` and runs its server loop against the
context. The pattern, mirroring `McpExtension`:

```rust
use xtop_extension_api::{Extension, ExtensionContext, ExtensionError, ExtensionManifest};

#[derive(Debug, Default)]
pub struct MyServer; // long-running integration, e.g. over stdio

impl Extension for MyServer {
    fn manifest(&self) -> ExtensionManifest {
        ExtensionManifest {
            id: "my-server".to_string(),
            name: "My server extension".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            description: "exposes xtop through my protocol".to_string(),
            servers: vec!["my-server".to_string()],
        }
    }

    fn run_server(
        &mut self,
        server_id: &str,
        ctx: &mut ExtensionContext,
    ) -> Result<(), ExtensionError> {
        if server_id != "my-server" {
            return Err(ExtensionError::Unknown(format!(
                "server '{server_id}' is not provided by this extension"
            )));
        }
        // Serve until the transport ends: tick the host and forward client
        // requests as plugin actions.
        loop {
            // ... read a request, then:
            ctx.tick();
            let response = ctx.execute_plugin("samurai", "system.summary", "")?;
            // ... write the response
        }
    }
}
```

A server-style host would create the extension, create
`ExtensionContext::new(&mut state)` over its live state, call
`run_server(server_id, &mut ctx)`, and map the error up. The kernel no
longer provides that host path. Extensions consume the published
`xtop-extension-api` `0.1.1` crate from the `extensions` repo; a path
dependency into `api/crates/` is a temporary local-development form (see
[architecture.md](architecture.md)).

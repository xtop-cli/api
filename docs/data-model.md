# Data model — `xtop_plugin_api::model`

> Note (2026-12-30): the current shared model for new consumers is
> `xtop_addon_api::model` (`xtop-addon-api 0.0.1`), which adds serde/default
> derives and network packet/error/drop/multicast/collision/MTU/link-speed
> and link state/carrier/duplex fields. `xtop_plugin_api::model` documented
> here remains the legacy `0.1.1` shape.

Current version: `0.1.1` (workspace/`plugin-api` version; see the 0.1.1 entry
in [changes.md](changes.md)).

The shared system data model lives in `xtop_plugin_api::model`
(`api/crates/plugin-api/src/model/`). The types are split by metric group:

| File | Types |
|---|---|
| `model/mod.rs` | `SystemDetails` container + the module re-exports |
| `model/system.rs` | `SystemSnapshot`, `SystemInfo`, `CpuInfo`, `LoadAvg` |
| `model/memory.rs` | `MemoryInfo`, `SwapInfo`, `MemoryDetails`, `PressureSample`, `ZramInfo` |
| `model/disk.rs` | `DiskInfo`, `DiskIOInfo`, `DiskDetails`, `DiskHealthInfo`, `PartitionInfo` |
| `model/network.rs` | `NetworkInfo`, `RouteInfo`, `NetworkDetails`, `WirelessInfo` |
| `model/process.rs` | `ProcessInfo`, `ProcessDetails` |
| `model/device.rs` | `BatteryInfo`, `GpuInfo` |

DR-1 makes this module the source of truth for external authors: every
struct below is defined once, here, and imported by the ecosystem crates —
never redefined. The `xtop` kernel does not link this crate; it keeps
internal copies of the same shapes under `xtop/src/core/plugin_contract`.
Every type is re-exported from `model` (so `xtop_plugin_api::model::<Type>`
stays stable) and from the crate root (`xtop_plugin_api::<Type>`).

All model structs derive `Debug, Clone`. `Default` is derived exactly where an
empty value is meaningful: `SystemSnapshot`, `SystemInfo`, `MemoryInfo`,
`SwapInfo`, `LoadAvg`, `SystemDetails`, and every extended detail struct —
`MemoryDetails`, `PressureSample` (also `Copy`), `ZramInfo`, `DiskDetails`,
`DiskHealthInfo`, `PartitionInfo`, `NetworkDetails`, `WirelessInfo`,
`RouteInfo` and `ProcessDetails`. The plain sample rows (`CpuInfo`,
`DiskInfo`, `DiskIOInfo`, `NetworkInfo`, `ProcessInfo`, `BatteryInfo`,
`GpuInfo`) deliberately stay non-`Default`: a zero-filled core row is not a
meaningful sample. None of the model types derive serde: they cross repo
boundaries as plain Rust values. Serde derives are reserved for types that are
persisted or configured: `AlertThresholds` (kernel config, see below) and the
glyph enums in `xtop-widget-api`.

Population facts in this document are grounded in the kernel's sinf provider
under `xtop/src/core/providers/sinf/` (`provider/` for refresh and snapshot
assembly, `provider/snapshot/` for the per-tick rows, `details/` for the
extended data) and the fallback probes under
`xtop/src/core/providers/sinf/platform/`. sinf supplies the cross-platform
data: CPU rows and `System::cpu_details()` (governor, temperatures, package
power), memory/swap and extended memory details, disks with mount options and
disk details/partitions/SMART, network interfaces (IPs, MAC, wireless) plus
routes and DNS servers, processes with `tasks()` thread counts and `user_id()`,
and the user table (`sinf::user::Users`). The platform tree is now only the
fallback for fields sinf does not expose per OS: battery probes on
Linux/macOS/Windows, GPU probes (`nvidia-smi`/sysfs) when sinf lists no GPUs,
macOS mount options (`mount(8)`), and the Windows SID→RID mapping for the
process user id. Targets without a dedicated platform module return empty
values.

## Struct inventory

| Struct | Module | Role |
|---|---|---|
| `SystemSnapshot` | `system.rs` | One sample of the whole machine, assembled once per tick. Container for every metric group below. |
| `CpuInfo` | `system.rs` | One logical CPU core. |
| `LoadAvg` | `system.rs` | 1/5/15-minute load averages. |
| `SystemInfo` | `system.rs` | Slowly changing machine identity (hostname, OS, kernel, desktop, shell, CPU model, package power). |
| `MemoryInfo` | `memory.rs` | Physical memory totals/usage, with a percent. |
| `SwapInfo` | `memory.rs` | Swap totals/usage, with a percent. |
| `MemoryDetails` | `memory.rs` | Buffers/cache/shared/slab, PSI pressure, zram devices and NUMA node count. |
| `PressureSample` | `memory.rs` | One PSI pressure average (`avg10`/`avg60`/`avg300`). |
| `ZramInfo` | `memory.rs` | One zram device: sizes, compression, algorithm. |
| `DiskInfo` | `disk.rs` | One mounted filesystem. |
| `DiskIOInfo` | `disk.rs` | Per-mount cumulative bytes and current throughput. |
| `DiskDetails` | `disk.rs` | Disk kind, inode usage, SMART `DiskHealthInfo` and partitions per mount. |
| `DiskHealthInfo` | `disk.rs` | Optional SMART/health fields (temperature, wear, power-on hours, sectors, model/serial/firmware). |
| `PartitionInfo` | `disk.rs` | One disk partition (device, parent, size, filesystem, mount point/options). |
| `NetworkInfo` | `network.rs` | One network interface: cumulative bytes, current throughput, IPs. |
| `RouteInfo` | `network.rs` | One system route (destination, gateway, interface, metric, prefix, flags). |
| `NetworkDetails` | `network.rs` | Per-interface MAC and `WirelessInfo` (SSID, signal, quality, frequency). |
| `WirelessInfo` | `network.rs` | Wireless interface data: SSID, signal dBm, link quality, frequency. |
| `ProcessInfo` | `process.rs` | One process, with the full forensic field set (P0/P1/P2 groups below). |
| `ProcessDetails` | `process.rs` | Extended per-process I/O, priority, affinity, security context, cgroup limits, TCP usage, thread kind, open files and namespaces. |
| `BatteryInfo` | `device.rs` | One battery (platform probe). |
| `GpuInfo` | `device.rs` | One GPU (`sinf::gpu::Gpus`, with `nvidia-smi`/sysfs fallback probes). |
| `SystemDetails` | `mod.rs` | Optional extended sinf data: `MemoryDetails`, `DiskDetails`, `NetworkDetails`, `ProcessDetails`, `RouteInfo` and DNS servers. |

`SystemSnapshot` fields: `cpus`, `memory`, `swap`, `disks`, `networks`,
`processes`, `load_avg`, `uptime`, `cpu_temp`, `disk_io`, `batteries`,
`gpus`, `sys_info`, `details`.

## What the kernel provider populates

The kernel's `SinfProvider` populates the snapshot as follows (paths are to
the sibling kernel repo, read-only reference; refresh/assembly lives under
`xtop/src/core/providers/sinf/provider/`):

| Struct / field | Source |
|---|---|
| `CpuInfo { name, usage, cpu_id, frequency, governor, temp_c }` | sinf `cpus()` per core for name/usage/frequency; governor and per-core temperature from `System::cpu_details()` where the platform exposes them (`None`/empty otherwise) |
| `MemoryInfo { total, used, available, free, percent }` | sinf memory getters; `percent = used/total*100`, `0.0` when total is 0; extended breakdown in `SystemDetails::memory` from `System::memory_details()` |
| `SwapInfo { total, used, free, percent }` | sinf swap getters; same percent rule |
| `DiskInfo { mount_point, total_space, available_space, used_space, percent, file_system, mount_options }` | sinf `Disks`; `used = total - available`; mount options from `Disk::mount_options()` (macOS falls back to the platform `mount(8)` probe when sinf returns none); extended data in `SystemDetails::disks` |
| `DiskIOInfo { name, read_bytes, write_bytes, read_speed, write_speed }` | sinf `DiskUsage` cumulative `total_*` counters; speeds from the per-refresh deltas over the elapsed time |
| `NetworkInfo { name, received, transmitted, rx_speed, tx_speed, ip }` | sinf `Networks`; cumulative `total_*` counters; speeds from the per-refresh deltas; `ip` from sinf `NetworkData::ip_networks()`; MAC/wireless in `SystemDetails::networks` |
| `ProcessInfo` | sinf `processes()` (see the P0/P1/P2 groups below); `user_id` from `Process::user_id()` (Windows maps the SID to its trailing RID), `thread_count` from `Process::tasks()`; extended per-process fields in `SystemDetails::processes` |
| `LoadAvg { one, five, fifteen }` | `System::load_average()` |
| `BatteryInfo` | platform `read_batteries()` — Linux `/sys/class/power_supply`, macOS `pmset`, Windows `GetSystemPowerStatus` (single aggregate battery); fallback platforms empty |
| `GpuInfo` | sinf `Gpus` (vendor/model/usage/memory); the shared `nvidia-smi` and sysfs probes run only when sinf lists no GPUs |
| `SystemInfo { hostname, os_version, kernel, desktop_env, shell, cpu_model, package_power_w }` | host/os/kernel/desktop/shell captured **once at provider construction**: `System::host_name()`, `System::long_os_version()`, `System::kernel_version()`, `XDG_CURRENT_DESKTOP`/`DESKTOP_SESSION`, `SHELL`/`ComSpec`; cached on the provider. `cpu_model` = the sinf CPU **brand** string of the first logical core at construction (`System::cpus()[0].brand()`, e.g. "Intel(R) Core(TM) i7-14650HX"); sinf fills it on every platform it supports — an empty brand yields `None`. `package_power_w` is refreshed **every tick** from sinf `CpuDetails.power_watts` (see below); `None` when sinf has no readable source |
| `SystemInfo::package_power_w` (sinf CPU details) | instantaneous package power in watts. On Linux sinf sums the RAPL domains under `/sys/class/powercap/intel-rapl:*` (or `intel-rapl-mmio`) whose `name` starts with `package-`: it reads `power_uw` directly when present, otherwise computes wrap-around-safe deltas of `energy_uj` against `max_energy_range_uj` at the refresh cadence (the first delta establishes a baseline and yields `None`). When RAPL is absent it falls back to the `zenpower`/`fam15h_power` hwmon `power*_input`/`*_average` sensors. An unreadable source also yields `None` — the value is never fabricated. macOS and Windows have no public package-power source and keep `None`; fallback platforms return `None` |
| `SystemSnapshot::cpu_temp` | maximum temperature over sinf `Components`, seeded with `CpuDetails.temperature_celsius` |
| `SystemSnapshot::uptime` | `System::uptime()` (seconds) |
| `SystemSnapshot::details` | `SystemDetails` populated by the sinf provider (see below); empty/default where the platform exposes nothing |

### `SystemDetails` — extended sinf data

`SystemSnapshot.details` is the additive home for platform data beyond the
classic per-tick structs. All fields are optional/empty when unavailable;
consumers must degrade gracefully.

- `memory: Option<MemoryDetails>`: buffers, page cache, shared memory,
  reclaimable slab, CPU/memory/I/O `PressureSample` PSI averages, zram
  devices and the NUMA node count.
- `disks: Vec<DiskDetails>`: one entry per mount with `kind` (HDD/SSD/…),
  inode total/free/percent, optional SMART `DiskHealthInfo` (healthy,
  temperature, wear, power-on hours, sectors, model/serial/firmware) and
  `PartitionInfo` entries.
- `networks: Vec<NetworkDetails>`: one entry per interface with the MAC
  address and optional `WirelessInfo` (SSID, signal dBm, link quality,
  frequency).
- `processes: Vec<ProcessDetails>`: extended process rows keyed by `pid`
  for the processes kept in the snapshot. Scalar fields (I/O bytes and
  syscalls, priority, nice, affinity, security context, cgroup memory
  limits, thread kind, namespaces) are collected for the top processes;
  the expensive TCP accounting and open-file lists are bounded to the top
  few.
- `routes: Vec<RouteInfo>` and `dns_servers: Vec<String>`: the system route
  table and configured DNS servers from sinf `Networks`.

The hardware inventory (`sinf::hardware::Hardware`) is intentionally not
part of the per-tick snapshot: it is exposed on demand by the kernel CLI
(`xtop hardware`) and the provider's `hardware_inventory()` method.

### `ProcessInfo` — field groups

The struct carries 22 fields in groups, all populated by the kernel (the
P0/P1/P2 markers below follow the provider source):

- Base: `pid`, `name`, `cpu_usage`, `memory`, `user_id`, `state`, `cmd`
  (first argv element).
- P0 (process identity): `exe_path`, `parent_pid`, `cmd_full` (full argv).
- P1 (forensics): `start_time` (epoch seconds — sinf reports the start
  time directly), `run_time` (`now - start_time`), `effective_user_id`,
  `group_id`, `cwd`, `thread_count` (sinf `Process::tasks` for the kept
  processes).
- P2 (resources): `open_files`, `open_files_limit`, `disk_total_read_bytes`,
  `disk_total_write_bytes`, `environ`, `session_id`.

Field count: 22 (7 base + 3 P0 + 6 P1 + 6 P2).

The UX9.1 process row needs (program + command + user name) are fully
covered by this set — no fields were added: `cmd`/`cmd_full`/`exe_path`
carry the program and its command line, and `user_id` (plus
`effective_user_id`) carries the numeric uid as a string. The uid → login
name mapping is **not** part of the data model (it is a display mapping):
widgets resolve it through `WidgetState::uid_to_name(uid)` (widget-api; the
kernel builds the table from `sinf::user::Users` — passwd/getpwent on unix,
Directory Services on macOS, local accounts on Windows — with `/etc/passwd`
parsing as fallback), keyed by the numeric uid; Windows exports the SID's
trailing RID as `user_id`, and widgets fall back to the numeric id when no
name exists. The recent per-process CPU samples a braille spark draws also
live on the widget view, not in the model:
`WidgetState::process_cpu_history(pid)` returns the bounded per-pid series
the kernel feeds each tick (see widget-contract.md).

Two ordering rules apply to `snapshot().processes`:

1. The provider pre-sorts by `cpu_usage` descending and truncates to a cap
   (`DEFAULT_MAX_PROCESSES = 200`, overridable through `XTOP_MAX_PROCESSES`)
   so per-tick work stays bounded.
2. The contract's `PluginContext::top_processes(n)` re-sorts and truncates
   itself, so the plugin-facing guarantee ("top n by CPU") never depends on
   producer ordering (see [plugin-contract.md](plugin-contract.md)).

## Snapshot lifecycle

One `SystemSnapshot` is produced per monitoring tick:

1. The kernel ticks at the configured interval (default `update_interval_ms`
   = 1000 in the kernel's `Config` default; `AppState::on_tick` in
   `xtop/src/core/state/app.rs`).
2. `provider.refresh_all()` refreshes sinf, disks, networks and
   components, and records the byte counters as baselines for the *next*
   rate computation (`prev_net_*`, `prev_disk_*` maps and `last_refresh`).
3. `provider.snapshot()` assembles the structs above into one
   `SystemSnapshot`.
4. The kernel caches the sample on `AppState` (`last_snapshot`) and every
   widget/action in that frame reads the same cached sample
   (`AppState::snapshot_cache()`); the render path never resamples the
   system. History buffers (per-core CPU, memory percent, summed network
   rx/tx *rates*) are pushed from the same sample.
5. Plugin tick handlers then run against a `PluginContext` whose read methods
   return the same snapshot family.

Before the first tick there is no sample: the widget view
(`WidgetState::snapshot()`) returns `None`, and the plugin host view
(`HostState::snapshot()`) falls back to forcing one fresh sample
(`AppState::snapshot()` clones the cache or samples once).

## Deliberately removed — Docker surface

M1.4 removed the dead Docker model surface from the contract:

- `DockerInfo` struct (was in `model.rs`),
- `SystemSnapshot::dockers` field,
- `SystemDataProvider::docker_info` default method and its root re-export.

Reason: nothing in the ecosystem consumed them. The kernel provider always
assigned an empty `dockers: vec![]`, and no widget, plugin or extension read
the field or the method. A repo-wide grep for "docker"/"DockerInfo" is now
empty inside `api`.

The kernel-side cleanup (M2.4) has since landed: the provider assigns no
`dockers` field and the composite
(`xtop/src/core/providers/composite.rs`) no longer overrides `docker_info`
(see [changes.md](changes.md)).

## `AlertThresholds` — serde contract

`AlertThresholds` lives in `xtop_plugin_api::host` (not in `model`) and is
re-exported at the crate root. It derives `Debug, Clone, Serialize,
Deserialize` (M1.2) — and deliberately nothing else: no `Default`, `Copy`
or `PartialEq` were added to the contract type (decision D8); the kernel
keeps its own defaults until M2 adopts the api type.

```rust
pub struct AlertThresholds {
    pub cpu_high: f64,
    pub mem_high: f64,
    pub disk_high: f64,
}
```

Serde contract: plain field names, **no rename attributes**. The JSON keys
are exactly `cpu_high`, `mem_high`, `disk_high` — the same keys the kernel
persists in its JSON config today (`Config.alerts` in
`xtop/src/core/config/schema.rs` uses an identical struct layout; M2.2
replaces that kernel copy with this type). The in-crate round-trip test pins
the exact serialized form:

```json
{"cpu_high":90.0,"mem_high":85.5,"disk_high":88.0}
```

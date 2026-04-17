# CICBYTE

> A protocol-driven marketplace for your personal dev projects — describe every project with one YAML protocol (Registry + manifest), then **sync, install, run** in one go. Desktop / CLI / MCP share a single data store.

> [中文](README.md) | **English**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/cicbyte/byte-app)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2-orange.svg)](https://tauri.app/)
[![Vue](https://img.shields.io/badge/Vue-3-42b883.svg)](https://vuejs.org/)

## What it solves

A developer's projects are scattered everywhere — local git repos, Docker images, cargo bins, sticky-note reminders. CICBYTE unifies them with one **protocol**:

- A **Registry** (YAML index) lists all your apps, merged across sources and de-duplicated by priority
- A **manifest** describes each app's install (git / cargo / docker) and runtime (command / ports / env)
- One command takes you from **sync → install → run**, with pid / port / logs fully managed

**Highlights:**

- **Fully local** — all data on your machine (SQLite + files); no cloud, no account, no subscription
- **Protocol-driven** — apps are YAML; a Registry can be any static host (GitHub raw / object storage / self-hosted)
- **Consistent across surfaces** — desktop (GUI) / CLI / MCP share one core, identical behavior
- **AI-native** — embedded MCP server lets Claude / Cursor query apps and trigger installs

## Features

- **Registry sync** — multi-source merge by priority, incremental updates (only re-fetch when `version` changes), offline reads from local cache
- **App install** — git clone / cargo install / docker pull, idempotent, re-install overwrites prior record
- **Process management** — `start` / `stop` manage `runtime.command`, record pid/port, tee logs to `logs/{id}.log`, port-conflict pre-check before launch
- **Project scan** — `cic scan` heuristically infers `package.json` / `Cargo.toml` / git remote / Dockerfile to draft a manifest
- **MCP tools** — 9 tools for AI to query apps and trigger install / start / stop (stdio + HTTP)
- **One-click install protocol** — `cicbyte://install/<id>` opens the desktop app at the detail page
- **Backup / restore** — export `data/` as zip or directory snapshot

## Quick start

### CLI (developers / automation)

```bash
cargo build --release -p cic        # produces target/release/cic
# or: cargo install --path apps/cli

# 1. Add a Registry source (pointing at a statically hosted index.yaml)
cic registry add myreg https://example.com/index.yaml --priority 100

# 2. Sync: fetch index + incrementally cache manifests locally
cic sync

# 3. Browse / install / run
cic apps                            # list all apps (multi-source merge)
cic info webdemo                    # view an app's manifest
cic install webdemo                 # install (git / cargo / docker)
cic start webdemo                   # start (records pid / port)
cic status webdemo                  # view run status + log path
cic stop webdemo                    # stop
```

### Desktop (end users)

Grab the Windows installer (`.msi` / `.exe`) from [GitHub Releases](https://github.com/cicbyte/byte-app/releases); if no prebuilt package is available this cycle, build from source per [Build](#build).

> Desktop targets Windows (msi / nsis). macOS / Linux users: use the CLI or build from source.

## One-click install protocol (cicbyte://install)

The desktop app registers the `cicbyte://` scheme. Place a link in a web page, doc, or README — clicking it opens CICBYTE desktop at the app's detail page (the user confirms install there):

```
cicbyte://install/webdemo
```

> Requires the desktop app installed first (the `cicbyte://` scheme is registered with the OS by the installer). CLI / source users: `cic install <app-id>`.

## CLI usage

`cic` supports `--json` on every command (script / AI friendly).

| Command | Description |
|:--|:--|
| `cic registry add/list/remove/enable/disable` | Registry source management |
| `cic sync` | Sync all enabled registries |
| `cic apps [--json]` | List all marketplace apps (multi-source merge) |
| `cic info <id>` | View an app's manifest |
| `cic scan <dir> [--output <path>]` | Scan a project dir to draft a manifest |
| `cic install <id> [--method git/cargo/docker]` | Install |
| `cic update <id>` / `cic uninstall <id>` | Update / uninstall |
| `cic installed` | List installed apps |
| `cic start <id>` / `cic stop <id>` / `cic status <id>` | Process management |
| `cic backup --output <path>` / `cic restore <path>` | Backup / restore |
| `cic mcp serve [--transport stdio/http]` | Run the MCP server |

## AI integration (MCP)

Embedded MCP server (`rmcp` v2.2) — configure in Claude Desktop / Cursor so AI can query and install your apps. **9 tools**:

| Tool | Description |
|:--|:--|
| `list_apps` | List apps (filter by `category` / `cached_only`) |
| `get_app` | View an app's manifest |
| `sync` | Sync all registries |
| `list_installed` / `get_installed` | Query installed apps |
| `install` / `uninstall` | Install / uninstall |
| `start` / `stop` | Start / stop an app |

```jsonc
// Claude Desktop / Cursor MCP config
{
  "mcpServers": {
    "cicbyte": { "command": "cic", "args": ["mcp", "serve"] }
  }
}
```

HTTP mode (multi-client / debugging): `cic mcp serve --transport http --port 8217`

## Registry protocol (YAML)

A Registry is a statically hosted `index.yaml` + one manifest per app. Both are YAML and can live on any static host (GitHub raw, object storage, self-hosted).

**index.yaml** (app index):

```yaml
version: v1
apps:
  - id: webdemo
    name: Web Demo
    category: web
    version: "1.0.0"
```

**app manifest (`apps/<id>.yaml`)**:

```yaml
schema: v1
id: webdemo
name: Web Demo
version: "1.0.0"
category: web
install:
  - git: { url: "https://github.com/user/webdemo" }
runtime:
  command: npm run dev
  ports: ["3000"]
```

Manifests support `install` (git / cargo / docker, multiple methods), `runtime` (command / ports / env), `deploy`, `docs`, `metadata`, `changelog`. Use `cic scan <dir>` to auto-draft one for a local project.

## Desktop

Built with Tauri v2 + Vue 3 + Ant Design Vue:

- **Dashboard** — stats overview + quick actions + recent apps
- **Store** — card grid + category filter + search + detail (copy deploy command)
- **Registries** — multi-source management (add / enable / priority / sync)
- **Installed** — list + start/stop buttons + run-status badges
- **Docs** — embedded VitePress site

## Architecture

```
byte-app/                     Cargo workspace
├── crates/core/              cicbyte-core: business logic + data layer + MCP (shared by CLI/Desktop)
├── apps/cli/                 cic: the CLI
├── apps/desktop/             Tauri v2 + Vue 3 desktop
│   ├── src/                  Vue frontend
│   └── src-tauri/            Rust backend (command layer + app state)
└── skills/cicbyte/           CICBYTE skill docs
```

All core logic lives in one Rust crate (`cicbyte-core`); CLI and desktop share the same logic and data layer for consistent behavior.

## Data location

```
~/.cicbyte/byte-app/                ← app root (override with CICBYTE_HOME)
├── config/config.toml              ← data_dir / API Key
└── data/                           ← data directory
    ├── db/cicbyte.db             ← SQLite (registries + installed_apps)
    ├── store/                      ← Registry cache (index + manifest)
    ├── installed/{category}/{id}/  ← git-installed apps
    └── logs/{id}.log               ← app run logs
```

`config/` is fixed under the app root; `data/` can be moved to an external drive / synced folder.

## Build

```bash
# Prereqs: Rust (stable), Node.js 18+, pnpm

# CLI + core + desktop backend
cargo build --workspace
cargo test -p cicbyte-core

# Desktop dev mode (launches a window)
cd apps/desktop && pnpm install && pnpm tauri dev

# Desktop packaging (produces msi / nsis)
cd apps/desktop && pnpm tauri build
```

## Tech stack

| Layer | Choice |
|:--|:--|
| Language | Rust |
| Database | SQLite (rusqlite bundled, zero external deps) |
| HTTP | reqwest + rustls (pure-Rust TLS) |
| MCP | official `rmcp` (stdio + StreamableHTTP) |
| Desktop | Tauri v2 |
| Frontend | Vue 3 + Ant Design Vue + Pinia |
| Docs | VitePress |

## License

[MIT](LICENSE) © cicbyte

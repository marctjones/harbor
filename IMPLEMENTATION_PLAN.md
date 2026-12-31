# Harbor Implementation Plan

Review snapshot: Harbor pins Rigging `main` at `87c5679cfa33007ba449bbece0d43ce7e2d20d65`.

Unmerged branch `add-brand-logo` (`52ee38d`) only adds a README logo. It does not change framework status.

## Overview

Harbor is a local desktop application framework — an alternative to Electron.
Harbor supports **only transports that are not TCP, UDP, or IP**. Unix sockets are the current Linux and macOS path. Named pipes fit that same rule and remain the planned Windows path.

The deny is enforced in Rigging. Harbor parses the frontend URL with Rigging, accepts HTTP and HTTPS only on Unix or pipe, calls `BrowserConfig::unix_only()`, and Rigging installs Harbor policy so TCP, Tor, UDP, IP, file, and public URLs stay refused.

Named pipes on Windows are still future work. The runtime path today is Unix sockets.

Harbor is a Cargo workspace whose only member besides itself is a `rigging` path (`rigging -> ../rigging`). A normal clone of Harbor alone does not contain that tree.

### External Link Handling

When a user clicks a link to an external website (not the local app), Harbor should:

1. Detect that the URL is external (not a local IPC transport URL such as `http::unix:` or `http::pipe:`)
2. Open the URL in the OS default web browser (`xdg-open` / `open` / `start`)
3. Not navigate the Harbor window to the external URL

This is still unimplemented (issue #52).

## Current status

**Phase 1 (Core Framework): complete**, plus CLI extras that the old plan never listed (`init`, `examples`, `check`, `--print-url`).

**Phase 5 (Servo Integration): Harbor loads local Unix pages through Rigging and refuses public URLs**

- Harbor depends on Rigging `87c5679` with features `unix` and `servo`
- Harbor parses the frontend URL with Rigging. HTTP and HTTPS load only on Unix or pipe. `scheme::unix///path` keeps the host absent
- `main.rs` calls `BrowserConfig::unix_only()` and `run_browser`
- Rigging installs Harbor policy from `allowed_transports`. TCP, Tor, UDP, IP, file, and public URLs are refused
- Named pipes stay unloaded until Rigging's pipe egress can open a connection
- 2026-02-01 commits and the old plan say the Flask demo rendered
- 2026-02-03 `TROUBLESHOOTING.md` says the window is blank
- 2026-05-13 troubleshooting update: HTTP over the Unix socket works (GET, 200 OK, 5820 bytes). Remaining blocker is **rendering**, not transport
- Rigging’s same-day commit added resource init and a continuous repaint loop. Harbor `main` has no later commit confirming the Flask page paints

**Milestone v0.2.0 is not “NOT STARTED”.** Embedding, connector injection, and CLI launch exist. End-to-end render, external links, and an enforced deny of TCP, UDP, and IP are open.

`ROADMAP.md` still shows a January–March 2026 Gantt chart. Treat this implementation plan as the status source.

## Servo Integration Architecture

1. **Rigging** = fork of servoshell core (chrome stripped) + embed API + extended transports
2. **Servo** = rendering engine. Rigging’s current build still uses path dependencies on a local Servo checkout. The fork integration branch is `develop` at Servo 0.9.0. Rigging does not build that tree yet
3. **Harbor** = Rigging + backend management + local IPC transports that are not TCP, UDP, or IP

```
┌─────────────────────────────────────────────────────────────────┐
│  HARBOR                              COMPASS                     │
│  - No browser chrome                 - Full browser chrome       │
│  - Backend management                - Per-transport switches    │
│  - Local IPC only                    - TCP/UDP hard off when off │
└─────────────────────────────┬───────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│  RIGGING                                                         │
│  - BrowserBuilder / BrowserConfig / BrowserEvent                 │
│  - Window management (winit/surfman)                             │
│  - UnixConnector injected for headed Servo                       │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│  SERVO                                                           │
└─────────────────────────────────────────────────────────────────┘
```

Harbor’s live embed call is `rigging::embed::BrowserBuilder` via Harbor’s `run_browser` re-export. Harbor re-exports `BrowserBuilder`, `BrowserConfig`, and `BrowserEvent`. Rigging’s crate root currently re-exports `UnixConnector`. Docs should teach those exported names.

## Phase 1: Core Framework ✓ COMPLETE

### 1.1 Configuration ✓

- [x] TOML configuration parsing
- [x] AppConfig struct
- [x] BackendConfig struct
- [x] FrontendConfig struct
- [x] SettingsConfig struct
- [x] Default values
- [x] `harbor check` loads and prints config
- [ ] Configuration validation beyond successful TOML parse
- [ ] Path expansion (`~/...`)

### 1.2 Backend Manager ✓

- [x] Process spawning
- [x] Socket existence waiting
- [x] Socket connectivity check
- [x] Graceful shutdown (SIGTERM)
- [x] Force kill fallback
- [x] Socket cleanup
- [x] `restart_on_crash` helper on `BackendManager`
- [ ] Call that restart helper from the running app loop
- [ ] Stdout/stderr capture that is actually read (pipes are set, output is not forwarded)
- [ ] Log forwarding

### 1.3 HarborApp ✓

- [x] Load from file
- [x] Start backend
- [x] Stop backend
- [x] Return run config
- [ ] Health check loop
- [ ] Event callbacks

### 1.4 CLI ✓

- [x] Run application from app.toml
- [x] Example runner (`--example hello-flask`)
- [x] Backend-only mode (`--backend-only`)
- [x] Print URL (`--print-url`)
- [x] `harbor init`, `harbor examples`, `harbor check`
- [x] Verbose logging flags via `--log-level`
- [x] Ctrl+C wait in backend-only / fallback paths

## Phase 2: Robustness

### 2.1 Error Handling

- [x] Basic error types
- [ ] Detailed error messages
- [ ] Error recovery suggestions
- [ ] Structured error logging

### 2.2 Process Management

- [ ] PID file management
- [ ] Orphan process cleanup
- [x] SIGINT handling on backend-only wait (`ctrlc`)
- [ ] SIGINT/SIGTERM handling that always stops the backend after a GUI session if the window close path fails
- [ ] Restart throttling

### 2.3 Socket Management

- [ ] Socket permission setting
- [ ] Abstract socket support (Linux)
- [ ] Socket in XDG runtime dir

## Phase 3: Windows Support

Not started. Named pipes fit Harbor’s transport rule because they are not TCP, UDP, or IP. `named-pipe` is a Cargo feature flag only. The `windows` crate is a dependency, unused for a pipe backend.

### 3.1 Named Pipe Backend

- [ ] Named pipe creation
- [ ] Pipe security descriptor
- [ ] Pipe connectivity check
- [ ] Windows process management

### 3.2 Platform Abstraction

- [ ] Unified socket/pipe interface
- [ ] Platform-specific paths
- [ ] Process signals on Windows

## Phase 4: Advanced Features

### 4.1 Multiple Backends

- [ ] Multiple backend config sections
- [ ] Dependency ordering
- [ ] Combined health checking

### 4.2 Backend Communication

- [ ] Health check endpoint
- [ ] Reload signal
- [ ] Metrics endpoint

### 4.3 Logging

- [ ] Backend log capture
- [ ] Log rotation
- [ ] Log level filtering
- [x] CLI `--log-level` when the Servo feature is off (Servo installs its own logger)

## Phase 5: Servo Integration [IN PROGRESS]

> Window launch is wired. A reliably painted Flask page is not confirmed on current `main`.

### 5.1 Fork servoshell into Rigging ✓ (Rigging’s work)

- [x] Servoshell embedding code lives in Rigging
- [x] Browser chrome not part of Harbor
- [x] Rigging headed window and event loop exist

### 5.2 Connector layer ✓ (Rigging’s work, different API than first planned)

- [x] `UnixConnector` with dynamic URL parsing
- [x] TCP and Tor connector types exist in Rigging for Compass. Harbor must not use them
- [x] Transport-aware URL parsing
- [x] Document exported Rigging names (`BrowserBuilder`, `UnixConnector`)

### 5.3 Inject Connector into Servo

- [x] `ServoBuilder::with_connector()` available from Rigging patches
- [x] Rigging injects `UnixConnector` when custom connector is enabled
- [ ] Runtime test that TCP, UDP, and IP URLs are refused (cannot be claimed while `unix_only()` is ignored)
- [ ] Confirm Harbor never falls back to Servo’s default TCP or IP stack

### 5.4 Rigging public API as Harbor uses it ✓

- [x] `BrowserConfig` with transport options
- [x] `BrowserBuilder` / Harbor `run_browser`
- [x] `BrowserEvent` callback from Harbor CLI (logs events)
- [x] Event loop runs until the window closes
- [ ] Navigation / title events useful to a host app
- [ ] External-link navigation event

The old 5.4 note “event loop currently init-only” is stale.

### 5.5 Integrate Harbor with Rigging

- [x] Harbor uses Rigging’s embedding API
- [x] `BrowserConfig::unix_only()` called
- [x] `ComposedConfig` with `socket_dir` set
- [x] Harbor compiles with the servo feature (when sibling `../rigging` and patched Servo exist)
- [x] Direct-fetch example shows Unix HTTP works outside the window (`examples/test_direct_fetch.rs`)
- [ ] Flask page visible in the Harbor window on current `main`
- [x] Deny of TCP, UDP, and IP enforced. Harbor requests `unix_only()` and Rigging installs that policy
- [ ] External link handling

### 5.6 Window Integration (in Rigging)

The old plan left every item unchecked. Rigging has implemented them; Harbor still depends on rendering being correct.

- [x] winit window creation (Rigging)
- [x] surfman GPU surface setup (Rigging)
- [x] WebRender rendering context (Rigging)
- [x] Event loop integration (Rigging)
- [x] Keyboard/mouse event forwarding (Rigging)
- [x] Resize handling (Rigging)
- [ ] Painted web content confirmed after the 2026-05-13 rendering-loop change

### 5.7 Testing

- [x] Harbor config unit tests
- [x] Manual/demo scripts and troubleshooting notes
- [ ] Unit tests for connector policy
- [ ] Integration test: Rigging renders static HTML
- [ ] Integration test: Harbor + Flask over UDS shows the page
- [ ] Integration test: External link opens OS browser
- [ ] Integration test: TCP, UDP, and IP URLs refused in Harbor

## Phase 6: Packaging

### 6.1 Application Bundling

- [ ] Linux: AppImage helper
- [ ] macOS: .app bundle helper
- [ ] Windows: MSIX helper

### 6.2 Examples

- [x] Flask example (`examples/hello-flask`)
- [x] Textual playground example
- [x] `test-window` and `test-direct-fetch` examples
- [ ] FastAPI example
- [ ] Node.js example
- [ ] Nginx static site example

`harbor examples` still lists only `hello-flask`.

## Milestones

### v0.1.0 - Basic Framework ✓ COMPLETE

- [x] Configuration parsing
- [x] Single backend management
- [x] Socket-based connectivity
- [x] CLI interface

### v0.2.0 - Servo Integration [IN PROGRESS]

- [x] Fork servoshell into Rigging
- [x] Connector injection into patched Servo
- [x] Unix connector for Harbor
- [x] Rigging embed API used by Harbor
- [x] Window and event loop via Rigging
- [ ] Painted Flask content in the window
- [ ] Deny of TCP, UDP, and IP enforced in the embed path
- [ ] External link delegation to OS browser
- [ ] Integration test: Harbor + Flask over UDS

### v0.3.0 - Production Ready

- [ ] Robust error handling
- [ ] Log capture
- [ ] Health monitoring

### v0.4.0 - Windows Support

- [ ] Named pipe backend (allowed transport; not TCP, UDP, or IP)
- [ ] Cross-platform API

### v0.5.0 - Advanced Features

- [ ] Multiple backends
- [ ] Metrics/health endpoints
- [ ] Reload support

### v1.0.0 - Stable Release

- [ ] Full documentation
- [ ] Packaging helpers
- [ ] Comprehensive examples

## Technical Debt

1. **Blank / unpainted window** still documented in `TROUBLESHOOTING.md`
2. Named pipes are allowed by Harbor URL policy and stay unloaded until Rigging's pipe egress exists
3. **Workspace symlink** to `../rigging` is required to build
4. **Backend logs** are piped and dropped
5. **Socket permissions** are whatever the backend process sets
6. **Open GitHub issues #49–#54** still describe window/embed tasks that the tree has partly landed
7. **`ROADMAP.md` dates** are in the past relative to 2026-05-13 code

## Dependencies

### Harbor

| Crate | Purpose |
|-------|---------|
| serde / toml | Config |
| clap | CLI |
| tokio | Async runtime |
| nix | Unix signals |
| ctrlc | Interrupt wait |
| rigging | Embed + Unix transport (`path = "rigging"`, features `unix`, `servo`) |
| hyper | Direct-fetch example |

### Rigging (`servo` feature)

Rigging currently builds Servo from path dependencies on a local checkout, plus winit, surfman, and related GUI crates. The fork integration branch is `develop` at Servo 0.9.0. Rigging does not build that tree yet.

## Testing Strategy

### Unit Tests

- Configuration parsing (present)
- Default values
- Path handling (path expansion not implemented)

### Integration Tests

- Backend start/stop
- Socket connectivity (`test-uds-http.sh`, `test_direct_fetch`)
- Health checking (restart helper untested from CLI)

### Manual Tests

- Flask example window (currently the open rendering question)
- Textual playground
- Long-running stability
- Resource cleanup

## Contributing

See AGENTS.md for AI assistant guidelines and coding standards.

# Harbor ⚓

Local desktop app framework: web frontends served by a local HTTP backend over a transport that is not TCP, UDP, or IP. Unix sockets are the Linux and macOS path. Named pipes fit the same rule and are the planned Windows path.

## Overview

Harbor enables building desktop applications where:
- **Frontend**: Servo window launched through Rigging
- **Backend**: Any HTTP server (gunicorn, nginx, Flask, FastAPI, etc.)
- **Transport**: Unix Domain Sockets (Linux/macOS) or Named Pipes (Windows)

Harbor supports **only** transports that are not TCP, UDP, or IP. Unix sockets and named pipes both fit. Ordinary `http://` and `https://` page loads, loopback TCP, UDP, and any IP transport are outside that rule.

The engine must **enforce** that deny. Harbor currently calls `BrowserConfig::unix_only()`. Rigging stores that request and does not enforce it. Headed mode injects a Unix connector as a side effect. Until the deny is enforced, a closed path to the public internet remains a product goal.

This architecture is meant to provide:
- **Security**: Page loads stay on local IPC. TCP, UDP, and IP stay refused even if a page, a backend, or Servo's default stack tries them
- **Performance**: Lower latency than TCP loopback
- **Simplicity**: Use familiar web technologies

## Quick Start

### 1. Create Configuration

```toml
# app.toml
[app]
name = "My App"
version = "1.0.0"

[backend]
command = "gunicorn"
args = ["--bind", "unix:/tmp/myapp.sock", "-w", "2", "app:create_app()"]
socket = "/tmp/myapp.sock"

[frontend]
url = "http::unix///tmp/myapp.sock/"
width = 1200
height = 800
```

### 2. Create Backend (Flask example)

```python
# app.py
from flask import Flask

def create_app():
    app = Flask(__name__)

    @app.route('/')
    def index():
        return '''
        <html>
        <head><title>My Harbor App</title></head>
        <body>
            <h1>Welcome to Harbor!</h1>
            <p>Running on Unix socket</p>
        </body>
        </html>
        '''

    return app

if __name__ == '__main__':
    app = create_app()
    app.run()
```

### 3. Run

```bash
harbor app.toml
```

## Configuration Reference

### `[app]` Section

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Application name |
| `version` | string | No | Version (default: "0.1.0") |
| `icon` | path | No | Application icon |
| `description` | string | No | Description |

### `[backend]` Section

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `command` | string | Yes | Command to start backend |
| `args` | array | No | Command arguments |
| `socket` | string | Yes | Socket path (Unix) or pipe name (Windows) |
| `workdir` | path | No | Working directory |
| `env` | table | No | Environment variables |
| `startup_timeout` | int | No | Seconds to wait (default: 30) |
| `restart_on_crash` | bool | No | Auto-restart (default: true) |

### `[frontend]` Section

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `url` | string | Yes | Transport-aware URL |
| `width` | int | No | Window width (default: 1024) |
| `height` | int | No | Window height (default: 768) |
| `title` | string | No | Window title (default: app name) |
| `resizable` | bool | No | Allow resize (default: true) |
| `decorated` | bool | No | Show frame (default: true) |
| `fullscreen` | bool | No | Start fullscreen (default: false) |

### `[settings]` Section

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `devtools` | bool | No | Enable devtools (default: false) |
| `log_level` | string | No | Log level (default: "info") |
| `user_agent` | string | No | Custom user agent |

## URL Format

Harbor uses transport-aware URLs from the Rigging library:

```
http::unix///tmp/app.sock/           # Unix socket (absolute path)
http::unix//var/run/app.sock/        # Unix socket (relative path)
http::pipe//myapp/                   # Windows named pipe
```

## Backend Examples

### Gunicorn (Python)
```toml
[backend]
command = "gunicorn"
args = ["--bind", "unix:/tmp/app.sock", "-w", "4", "app:app"]
socket = "/tmp/app.sock"
```

### uWSGI (Python)
```toml
[backend]
command = "uwsgi"
args = ["--socket", "/tmp/app.sock", "--wsgi-file", "app.py"]
socket = "/tmp/app.sock"
```

### Nginx
```toml
[backend]
command = "nginx"
args = ["-c", "/path/to/nginx.conf"]
socket = "/tmp/app.sock"
```

### Node.js
```toml
[backend]
command = "node"
args = ["server.js"]
socket = "/tmp/app.sock"
env = { SOCKET_PATH = "/tmp/app.sock" }
```

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Harbor Application                      │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────┐         ┌──────────────────────────┐  │
│  │     Frontend     │  local  │        Backend           │  │
│  │  (Servo window)  │◄───────►│  (gunicorn/nginx/etc)    │  │
│  │                  │   IPC   │                          │  │
│  │  - HTML/CSS/JS   │         │  - Flask/FastAPI/etc     │  │
│  │  - User Input    │         │  - Business Logic        │  │
│  │  - Rendering     │         │  - Data Processing       │  │
│  └──────────────────┘         └──────────────────────────┘  │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

Harbor launches that window with `rigging::embed::BrowserBuilder`. Harbor's library re-exports `BrowserBuilder`, `BrowserConfig`, and `BrowserEvent`.

## Security

Harbor's intended security model:

1. **No TCP, UDP, or IP transports**: Page loads use Unix sockets or named pipes only
2. **Enforced deny**: The engine must refuse TCP, UDP, and IP even when a page, a backend, or Servo's default stack tries them
3. **Local backend listener**: The backend is meant to listen only on the configured local IPC path
4. **File Permissions**: A Unix socket should have user-only access (0600)
5. **Process Isolation**: Backend runs as a child process
6. **No Ports**: Harbor apps should open no TCP or UDP ports

Current status: Harbor requests Unix-only mode with `BrowserConfig::unix_only()`. **`unix_only()` is not enforced yet.** A Unix fetch over the socket can succeed while the window still stays blank. See `TROUBLESHOOTING.md` and `IMPLEMENTATION_PLAN.md`.

## Comparison with Electron/Tauri

| Feature | Harbor | Electron | Tauri |
|---------|--------|----------|-------|
| Engine | Servo | Chromium | System webview |
| Backend | Any HTTP server | Node.js | Rust |
| Bundle Size | ~20MB | ~150MB | ~3MB |
| Memory | Lower | Higher | Lower |
| Transport | Unix socket / named pipe | IPC | IPC |
| Frontend | Standard Web | Standard Web | Standard Web |

## Platform Support

- **Linux**: Unix Domain Sockets. Runtime path exists. Deny of TCP, UDP, and IP is not enforced yet
- **macOS**: Unix Domain Sockets. Same enforcement gap
- **Windows**: Named Pipes. Allowed by the transport rule. Not implemented yet

## License

Mozilla Public License 2.0 (MPL-2.0)

## Dependencies

Harbor uses **Rigging** for browser embedding and transport support. Rigging provides:
- An embed API Harbor actually calls: `BrowserBuilder`, `BrowserConfig`, and `BrowserEvent`
- Transport-aware URL parsing, including `http::unix:` and `http::pipe:`
- Unix socket support. Named pipes remain a planned Harbor transport

See [Rigging](https://github.com/marctjones/rigging) for more details.

## Related Projects

- [Rigging](https://github.com/marctjones/rigging) - Servo embedding and transport library
- [Compass](https://github.com/marctjones/compass) - Privacy-focused sibling browser
- [Corsair](https://github.com/marctjones/corsair) - Tor daemon used beside Compass until Arti can be embedded safely in Rigging

# Harbor Implementation Plan

Updated 31 Dec 2026, America/New_York.

Harbor is a local thick client. It loads local servers over Unix sockets or named pipes. It does not load TCP, UDP, IP, Tor, or public DNS. HTTP and HTTPS are allowed as the inner protocol on that local socket.

Harbor depends on Rigging only. Rigging enforces the deny. Harbor does not depend on Servo.

## Current pins

| Tree | Commit |
| --- | --- |
| Harbor `main` | `acff58c` |
| Rigging pin in Harbor | `87c5679` |
| Rigging `main` | `700dff8`, Servo `acbcc0c3` |

Harbor is behind current Rigging. Issue #61 tracks the pin bump.

## Current status

Harbor `main` at `acff58c` loads a local Unix page through Rigging and refuses a public URL:

- Frontend URLs are parsed with Rigging
- `BrowserConfig::unix_only()` installs Harbor policy
- A live Unix load painted. `https://example.com/` was refused
- Named pipes are part of Harbor local policy in current Rigging. Harbor's own pin is older than that Rigging revision

The older blank-window note is stale for the Unix load that was checked. Harbor #59 can close once that check is accepted. External links still need to open in the OS browser (#52).

## Architecture review, 31 Dec 2026

Harbor does not host Servo and does not speak HTTP itself. The request-hook split stays in Rigging and the Servo fork. Harbor's remaining network work is to pin current Rigging and keep the local-only policy.

Do not add a Harbor Servo fork, a localhost rewrite, or a TCP port for the app server.

## Remaining Harbor work

- [ ] Pin current Rigging (#61)
- [ ] Open external links in the OS browser (#52)
- [ ] Windows named pipes, after the current Rigging pipe egress (#7)
- [ ] Backend supervision that is still unfinished: signals, PID files, socket permissions, logs, config
- [ ] Later: control channel on the same local socket (#57)
- [ ] TUI experiment stays separate from this load path

Older issues that ask Harbor to patch Servo URLs or connectors are superseded. The parser and the deny live in Rigging.

## Milestones

- Harbor local client. Unix load through Rigging landed. Remaining: pin current Rigging, external links, pipes on Windows.
- Painted page loads. Unix paint was checked on `acff58c`. Recheck after the Rigging pin bump.
- Hard-off transports. Harbor policy refuses TCP, Tor, UDP, IP, file, and public URLs.
- Harbor control channel. Later.
- Harbor TUI experiment. Separate milestone `Future: TUI-to-GUI Rendering`.

## Checks

- `http::unix///tmp/app.sock/` paints
- `https://example.com/` fails
- After the pin bump, repeat both checks

## Contributing

Land finished work on `main`. Do not open a pull request.

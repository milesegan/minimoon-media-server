# MiniMoon Media Server

The LAN media server behind the MiniMoon and Matinee apps, written in **Blood** (`blood 0.0.22`).
It shares folders of music, video, and photos with devices on the same network over the MiniMoon
Media Protocol (MMP) v1, specified in
[docs/minimoon-media-protocol-v1.md](docs/minimoon-media-protocol-v1.md).

- **One index, one request.** Clients download the whole index of every shared folder, with a
  weak ETag and `304 Not Modified`, and keep a local copy.
- **Facts, not interpretation.** Audio tags are read with
  [`blood-audio-metadata`](https://github.com/milesegan/blood-audio-metadata), video container
  metadata (codecs, HDR, Dolby Vision, tracks, cover art) with
  [`remux.blood`](https://github.com/8bury/remux.blood), and Bonjour `_mmserver._tcp.local.`
  advertising with [`mdns-sd`](https://github.com/milesegan/mdns-sd).
- **Read-only.** Nothing is ever written into the shared folders, and symbolic links are never
  followed.
- **No accounts.** Open to the local network by default, with an optional six-digit pairing
  code for new devices and HMAC-SHA256 signed media URLs.
- **Native desktop UI.** Built directly in Blood using `pkg/ui`, `pkg/ui/app`, and
  `pkg/ui/desktop` — no Electron, WebView, or Node toolchain required.

## Workspace layout

- `packages/core/` (`minimoon` library) — MMP v1 HTTP/1.1 server, streaming range & SSE support, SQLite
  index (`bsqlite`), audio & video readers, artwork resizing (`image`), Bonjour (`mdns_sd`),
  FSEvents & DiskArbitration platform shim (`packages/core/c/platform.c`), and idle-sleep assertions.
- `packages/cli/` (`minimoon.cli`) — Terminal server binary with animated progress bar, ETA, pairing
  code output, and Ctrl-C shutdown.
- `packages/app/` (`minimoon.app`) — Native desktop UI application running the server in-process.
- `vendor/audio_metadata/` — Vendored copy of `milesegan/blood-audio-metadata` with its package
  name normalized from `audio-metadata` to `audio_metadata` for Blood's package naming rules.

## CLI

Run directly from the workspace:

```sh
blood run minimoon.cli.main -- ~/Music ~/Movies
```

Or build a standalone native binary:

```sh
blood build minimoon.cli.main
./cli ~/Music ~/Movies
```

Options:

- `--data-dir <dir>`: where `settings.json`, `index.sqlite`, and `art-cache/` live (defaults to
  `~/Library/Application Support/com.plastaq.sync-server/media-server` on macOS).
- `--port <port>`: TCP port to listen on (default `41325`).
- `--bind <address>`: IPv4 address to bind (default `0.0.0.0`, all IPv4 interfaces).
- `--name <name>`: display name shown to devices (saved).
- `--pairing` / `--open`: require a 6-digit pairing code for new devices, or allow open LAN
  access (saved).
- `--no-bonjour`: disable `_mmserver._tcp` Bonjour advertising.
- `--reindex`: re-read metadata for every indexed file.
- `-v`, `--verbose`: verbose output.

## Desktop app

Run directly from the workspace:

```sh
blood run minimoon.app.main
```

Or build a standalone native binary:

```sh
blood build minimoon.app.main
./app
```

Or build a packaged macOS `.app` bundle (and optional `.dmg`):

```sh
./scripts/bundle-macos.sh          # -> build/MiniMoon Media Server.app
./scripts/bundle-macos.sh --dmg    # also creates build/MiniMoon-Media-Server-<version>.dmg
```

It accepts `--data-dir <dir>` and `--port <port>` and shares the same data directory as the CLI
by default, so don't run both against the same data directory simultaneously.

## Testing and verification

```sh
blood check
blood test
blood lint
```

- `packages/core/core_tests.blood` and `packages/core/integration_tests.blood` test all core modules plus live
  end-to-end HTTP/1.1 servers (index, gzip, 304, byte ranges, `If-Range`, JPEG artwork resize,
  pairing, HMAC signed URLs, and device revocation).
- `packages/cli/cli_tests.blood` tests CLI option parsing, table & count formatting, progress bar/ETA
  rendering, and folder status monitoring.
- `packages/app/app_tests.blood` tests UI formatting, folder status summarization, pairing/toast state
  transitions, and headless UI scene rendering (`ui.FakeShell` + `ui.OutlineText`).

## HTTP API

All routes live under `/v1`; see [docs/minimoon-media-protocol-v1.md](docs/minimoon-media-protocol-v1.md)
for the full specification.

| Route | Purpose |
|---|---|
| `GET /v1/server` | Server id, name, auth mode, protocol version/features, shared folders, and current index ETags |
| `GET /v1/index[?view=files]` | Full metadata index or lightweight file list (with weak ETag and gzip) |
| `GET /v1/items/{id}/content` | Streaming file bytes with HTTP Range, `If-Range`, `If-None-Match`, and mid-transfer verification |
| `GET /v1/items/{id}/art[?maxSize=N]` | Embedded artwork or image item, optionally resized to JPEG and cached |
| `GET /v1/items/{id}/lyrics` | Embedded lyrics as `text/plain` |
| `GET /v1/events` | Server-Sent Events (`index-changed`, `folder-availability`, `shared-folders-changed`) |
| `POST /v1/pair`, `POST /v1/pair/{id}/confirm` | 6-digit pairing challenge & Bearer token issuance |
| `GET /v1/items/{id}/content-url`, `GET /v1/c/{id}?…` | HMAC-SHA256 signed content URLs |

# MiniMoon Media Server

Stream music and video from your computer to MiniMoon and Matinee on your local network.
Choose the folders to share and leave the server running. Your files stay on your
computer, and the server never writes to them.

This branch is the **Blood** (`blood 0.0.23`) port of MiniMoon Media Server, including a
native desktop UI built directly with `pkg/ui`, `pkg/ui/app`, and `pkg/ui/desktop`.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/minimoon-dark.png">
    <img src="docs/minimoon-light.png" width="640" alt="MiniMoon Media Server sharing Music and Films, with one active stream and a pairing request from Kitchen">
  </picture>
</p>

## Desktop app

1. **Build and open MiniMoon Media Server.** Run directly with Blood or package a macOS
   `.app` bundle (and optional `.dmg`) using `./scripts/bundle-macos.sh`.
2. **Choose who can connect.** By default, any device on your local network can
   access shared files without an account. Turn on **Require a pairing code** to
   approve new devices with a six-digit code.
3. **Select Add Folder…** and choose a folder. Once the first scan finishes,
   the server shares files in that folder and its subfolders, including files
   other than music and video. It skips hidden files and symbolic links.
4. **Connect from MiniMoon or Matinee** on the same network. Select the server
   by name. If pairing is on, enter the code shown on your computer.

You can pause sharing, rename the server, revoke a device, or keep the computer
awake from the same window. The window adapts automatically to macOS Dark and
Light appearance. On macOS, the server already prevents idle sleep during
playback and for ten minutes afterward.

## Command line

The CLI runs the same server without a window. It shares settings, the library
index, and port `41325` with the desktop app. Quit the desktop app first, or use
a separate `--data-dir` and `--port` to run both.

```sh
blood run minimoon.cli.main -- --pairing ~/Music ~/Movies
```

Or build a standalone native binary:

```sh
blood build --release minimoon.cli.main -o build/minimoon-media-server
./build/minimoon-media-server --pairing ~/Music ~/Movies
```

Use paths to existing folders. Each path is added to the saved list. On later
runs, start the server with no folder arguments. The terminal shows scan
progress, folder availability, unreadable paths, and pairing codes.
Press Ctrl+C to stop the server.

### CLI options

| Option | What it does |
| --- | --- |
| `--name <name>` | Save the name devices see. Defaults to the computer's host name. |
| `--pairing` | Require a code for new devices. This setting is saved. |
| `--open` | Allow any device on the network to connect. This setting is saved. |
| `--port <port>` | Listen on a different port. The default is `41325`. |
| `--bind <address>` | Listen on one IP address. Defaults to all IPv4 interfaces. |
| `--no-bonjour` | Disable Bonjour discovery via `_mmserver._tcp`. |
| `--data-dir <dir>` | Choose where to store settings, the index, and cached artwork. |
| `--reindex` | Reread metadata for every file in the background. |
| `-v`, `--verbose` | Log requests and scans. |
| `-h`, `--help` | Show usage and options. |

## How the library works

The server scans each folder at startup, after file changes, and every 30 minutes.
It publishes a scan in one step once it has read metadata for new and changed
files, streaming metadata out of SQLite into compressed index representations so
steady-state memory stays low. Unreadable paths are omitted. The server checks
the volume before and after each scan so unplugging a drive doesn't look like
deleting its contents.

The default data directory is `com.plastaq.sync-server/media-server` under the
platform's app-data directory (`~/Library/Application Support` on macOS).

- **Back up `settings.json`.** It holds the server identity, shared folder IDs,
  names, mount points, pairing state, file revision overrides, and the macOS
  event cursor. A scan can't reconstruct these settings.
- **The index is rebuildable.** `index.sqlite` stores each folder's last published
  snapshot, metadata, and read status. Rebuilding it preserves file IDs and revisions.

### File changes and metadata

Some tag editors preserve file size and modification time. When the watcher
reports a write and the file's change time advances, the server increments
its revision (`rev`). On macOS, FSEvents replays changes made while the server
was stopped and DiskArbitration monitors volume mount/unmount transitions.

Audio tags are read with [`blood-audio-metadata`](https://github.com/milesegan/blood-audio-metadata),
video container metadata (codecs, tracks, HDR, Dolby Vision, cover art) with
[`remux.blood`](https://github.com/8bury/remux.blood), and Bonjour `_mmserver._tcp.local.`
advertising with [`mdns-sd`](https://github.com/milesegan/mdns-sd). Metadata reads
run on bounded worker tasks, retry temporary failures with backoff, and refresh
older metadata in the background when a reader changes.

## HTTP API

The [MiniMoon Media Protocol v1](docs/minimoon-media-protocol-v1.md) defines
discovery, pairing, and streaming. Clients can fetch the full library in one
request, cache it locally, and send the weak ETag in `If-None-Match`. An
unchanged index returns `304 Not Modified`, and uncompressed `/v1/index`
responses inflate in bounded 64 KiB chunks.

| Request | Response |
| --- | --- |
| `GET /v1/server` | Server identity, authentication mode, protocol features, shared folders, and index ETags |
| `GET /v1/index` | Full library index. Add `?view=files` for the file list. |
| `GET /v1/items/{id}/content` | File bytes with range, `If-Range`, and `If-None-Match` support |
| `GET /v1/items/{id}/art` | Embedded artwork. Add `?maxSize=N` for a resized JPEG. |
| `GET /v1/items/{id}/lyrics` | Embedded lyrics as plain text |
| `GET /v1/events` | Server-sent events for index, folder availability, and shared folder changes |
| `POST /v1/pair`, `POST /v1/pair/{pairingId}/confirm` | Start pairing and confirm the six-digit code |
| `GET /v1/items/{id}/content-url`, `GET /v1/c/{id}?…` | Get and use a signed URL for players that can't send authentication headers |

## Workspace layout

- `packages/core/` (`minimoon` library) — MMP v1 HTTP/1.1 server, streaming range & SSE support,
  SQLite index (`bsqlite`), audio & video readers, artwork resizing (`image`), Bonjour (`mdns_sd`),
  FSEvents & DiskArbitration platform shim (`packages/core/c/platform.c`), and idle-sleep assertions.
- `packages/cli/` (`minimoon.cli`) — Terminal server binary with animated progress bar, ETA,
  pairing code output, and Ctrl+C shutdown.
- `packages/app/` (`minimoon.app`) — Native desktop UI application running `MediaServer` in-process.
- `vendor/audio_metadata/` — Vendored copy of `milesegan/blood-audio-metadata`.

## Build and test from source

Run these commands from the repository root with Blood (`0.0.23`):

```sh
# Run the desktop app with separate test data and an available port
blood run minimoon.app.main -- --data-dir ./test-data --port 0

# Build a packaged macOS .app bundle (and optional .dmg)
./scripts/bundle-macos.sh          # -> build/MiniMoon Media Server.app
./scripts/bundle-macos.sh --dmg    # -> build/MiniMoon-Media-Server-<version>.dmg

# Build the release CLI binary
blood build --release minimoon.cli.main -o build/minimoon-media-server

# Type-check, lint, and test core, CLI, and headless desktop UI
blood check
blood lint packages/app/
blood test packages/core/ packages/cli/ packages/app/
```

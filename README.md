# Ollumo Media Server

Stream music and video from your computer to MiniMoon and Ollumo on your local network.
Choose the folders to share and leave the server running. Your files stay on your
computer, and the server never writes to them.

**[Download for macOS](https://github.com/milesegan/ollumo-media-server/releases/latest/download/Ollumo-Media-Server.dmg)** ·
**[Download for Windows](https://github.com/milesegan/ollumo-media-server/releases/latest/download/Ollumo-Media-Server-setup.exe)** ·
[Command line](#command-line)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/ollumo-dark.png">
    <img src="docs/ollumo-light.png" width="900" alt="Ollumo Media Server sharing three folders, with Cello Suite No. 1 playing on Maya’s iPhone and two more connected devices">
  </picture>
</p>

## Desktop app

1. **Install and open Ollumo Media Server.** On macOS, open the DMG and drag the
   app to Applications. It needs a Mac with Apple silicon.
   On 64-bit Windows, run the setup executable.
2. **Choose what to share.** The app offers your own music and video folders. You
   can also choose another folder or drop one in the window. Once the first scan
   finishes, the server shares files in that folder and its subfolders, including
   files other than music and video. It skips hidden files and symbolic links.
3. **Choose who can connect.** By default, any device on your local network can
   access shared files without an account. Select **Only devices I approve** to
   give each new device a six-digit code. You can change this later with
   **Ask new devices for a code**.
4. **Connect from MiniMoon or Ollumo** on the same network. Select the server
   by name. If the server asks for a code, enter the one shown on your computer.

The window shows your folders, your devices and what they're playing. You can
pause sharing, or point at a folder or device and select **…** to rename, rescan or
stop sharing a folder and to disconnect a device. A right-click works too. **Settings** has the server's name, its address, starting
at login and never sleeping. On macOS and Windows, the server already prevents
idle sleep during playback and for ten minutes afterward.

Closing the window keeps the server running, with an icon in the menu bar on macOS
or the notification area on Windows and Linux. The icon shows what's playing and
any code that's waiting. Select **Quit** there to stop the server. If your Linux
desktop has no notification area, closing the window quits the app.

If another app uses the server's port, the app offers a free one and remembers it.

### Updates

Ollumo Media Server was called MiniMoon Media Server up to v1.2.2. It keeps your
folders, devices and settings. If you install it from the DMG, quit MiniMoon Media
Server first and move it to the Trash. On Windows, the installer replaces it.

The app checks for updates at launch. You can also select **Check for updates**
in **Settings**, in the icon's menu or, on macOS, in the app's menu.
Starting with v1.0.8, select **Install update** to verify and install a signed
update, then **Restart now** once playback stops.

If you're upgrading from an earlier version or the app can't update itself,
download the latest installer from [GitHub Releases](https://github.com/milesegan/ollumo-media-server/releases/latest).

## Command line

The CLI runs the same server without a window. It shares settings, the library
index and port `41325` with the desktop app. Quit the desktop app first, or use
a separate `--data-dir` and `--port` to run both.

Use Cargo from a stable Rust installation to build the CLI from GitHub.
This example shares two folders with pairing enabled.

```sh
cargo install --locked --git https://github.com/milesegan/ollumo-media-server minimoon-media-server
minimoon-media-server --pairing ~/Music ~/Movies
```

Use paths to existing folders. Each path is added to the saved list. On later
runs, start the server with just `minimoon-media-server`. The terminal shows
scan progress, folder availability, unreadable paths and pairing codes.
Press Ctrl+C to stop the server.

### CLI options

| Option | What it does |
| --- | --- |
| `--name <name>` | Save the name devices see. Defaults to the computer's host name. |
| `--pairing` | Require a code for new devices. This setting is saved. |
| `--open` | Allow any device on the network to connect. This setting is saved. |
| `--port <port>` | Listen on a different port. The default is the one saved in the desktop app, or `41325`. |
| `--bind <address>` | Listen on one IP address. Defaults to all IPv4 interfaces. |
| `--no-bonjour` | Disable Bonjour discovery via `_mmserver._tcp`. |
| `--data-dir <dir>` | Choose where to store settings, the index and cached artwork. |
| `--reindex` | Reread metadata for every file in the background. |
| `-v`, `--verbose` | Log requests and scans. |
| `-h`, `--help` | Show usage and options. |

## How the library works

The server scans each folder at startup, after file changes and every 30 minutes.
It publishes a scan in one step once it has read metadata for new and changed
files. Unreadable paths are omitted. The server checks the volume before and
after each scan so unplugging a drive doesn't look like deleting its contents.

The default data directory is `com.plastaq.sync-server/media-server` under the
platform's app-data directory (`~/Library/Application Support` on macOS).

- **Back up `settings.json`.** It holds the server identity, shared folder IDs,
  names, mount points, pairing state, file revision overrides and the macOS
  event cursor. A scan can't reconstruct these settings.
- **The index is rebuildable.** `index.sqlite` stores each folder's last published
  snapshot, metadata and read status. Rebuilding it preserves file IDs and revisions.

### File changes and metadata

Some tag editors preserve file size and modification time. When the watcher
reports a write and the file's change time advances, the server increments
its revision (`rev`). On macOS, FSEvents replays changes made while the server
was stopped. Linux and Windows use `notify`.

The [audio reader](src/reader/audio.rs) uses the apps' `minimoon_tags` code
with `lofty`. The [video reader](src/reader/video/) identifies codecs, tracks,
HDR and Dolby Vision. Metadata reads run on worker threads with a time limit.
The server retries temporary failures with backoff and refreshes older metadata
in the background when a reader changes.

## HTTP API

The [MiniMoon Media Protocol v1](docs/minimoon-media-protocol-v1.md) defines
discovery, pairing and streaming. It replaces the old Sync server endpoints
on port `41324`. MiniMoon and Ollumo handle the migration.

Clients can fetch the full library in one request, cache it locally and send
the weak ETag in `If-None-Match`. An unchanged index returns `304 Not Modified`.

| Request | Response |
| --- | --- |
| `GET /v1/server` | Server identity, authentication mode, protocol features, shared folders and index ETags |
| `GET /v1/index` | Full library index. Add `?view=files` for the file list. |
| `GET /v1/items/{id}/content` | File bytes with range, `If-Range` and `If-None-Match` support |
| `GET /v1/items/{id}/art` | Embedded artwork. Add `?maxSize=N` for a resized JPEG. |
| `GET /v1/items/{id}/lyrics` | Embedded lyrics as plain text |
| `GET /v1/events` | Server-sent events for index, folder availability and shared folder changes |
| `POST /v1/pair`, `POST /v1/pair/{pairingId}/confirm` | Start pairing and confirm the six-digit code |
| `GET /v1/items/{id}/content-url`, `GET /v1/c/{id}?…` | Get and use a signed URL for players that can't send authentication headers |

## Build from source

Run these commands from the repository root with stable Rust and Cargo. The
desktop app uses [Rune](https://github.com/anomalyco/rune), pinned in
[gui/Cargo.toml](gui/Cargo.toml).

On Linux, install OpenSSL development headers and `pkg-config`. The desktop
app also needs `libxkbcommon` and `libwayland-client`, plus `libxkbcommon-x11`
for X11.

```sh
# Run the desktop app with separate test data and an available port
cargo run --locked -p minimoon-media-server-gui -- --data-dir ./test-data --port 0

# Build the desktop app in release mode
cargo build --locked --release -p minimoon-media-server-gui

# Run the CLI from the checkout
cargo run --locked --release -- ~/Music ~/Movies

# Test the server, CLI, headless desktop UI and signed updater
cargo test --locked --workspace --all-features
```

Plain `cargo build` and `cargo test` target the server library and CLI.
See [Signed desktop updates](docs/signed-updates.md) for local update tests,
release signing and platform packaging.

### Embed the server in Rust

The desktop app runs `MediaServer` in the same process as the UI.
In an async function, pass the data directory and the path of a folder to share.

```rust
use minimoon_media_server::{LibraryOptions, MediaServer, ServerOptions};

let options = ServerOptions::new(LibraryOptions::new(data_dir));
let server = MediaServer::start(options).await?;
let folder_id = server.library().add_shared_folder(path, None)?;
```

Use `Library` to manage shared folders, reindex files and inspect scan errors.
`MediaServer` controls sharing, pairing, device access, the server name and
sleep prevention. Call `server.shutdown().await` when you're done.

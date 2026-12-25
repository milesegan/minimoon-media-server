# MiniMoon Media Server

The LAN media server behind the MiniMoon and Matinee apps. It shares folders of music and
video with devices on the same network over the MiniMoon Media Protocol (MMP) v1, specified in
[docs/minimoon-media-protocol-v1.md](docs/minimoon-media-protocol-v1.md).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/minimoon-dark.png">
    <img src="docs/minimoon-light.png" width="640" alt="MiniMoon Media Server sharing Music and Films, with one active stream and a pairing request from Kitchen">
  </picture>
</p>

- **One index, one request.** Clients download the whole index of every shared folder, with a
  weak ETag and `304 Not Modified`, and keep a local copy.
- **Facts, not interpretation.** Tags are read with a copy of the apps' own tag reader, and
  video stream facts (codecs, HDR, Dolby Vision, tracks) with a native Rust reader.
- **Read-only.** Nothing is ever written into the shared folders.
- **No accounts.** Open to the local network by default, with an optional six-digit pairing
  code for new devices.

This replaces the Sync server's protocol (`/files`, `/file-by-path` on port 41324), which is
gone. The apps handle the move to MMP.

## CLI

```sh
cargo install minimoon-media-server
minimoon-media-server ~/Music ~/Movies
```

From a source checkout:

```sh
cargo run --release -- ~/Music ~/Movies
```

Folders given on the command line are added to the saved shared folders, so later runs need no
arguments. The server publishes everything under its shared folders. It prints a
summary that marks any shared folder it isn't serving yet: a folder is shared only once its first
index is complete. In a terminal, a progress bar shows indexing and background metadata updates.
The server then prints a line when a folder becomes shared or goes offline, a line once the first
scan has indexed everything, and a pairing code whenever a device asks to pair.

Options:

- `--data-dir <dir>`: where the settings, index and art cache live. The default is
  `com.plastaq.sync-server/media-server` in the platform's app-data folder (on macOS,
  `~/Library/Application Support`).
- `--port <port>`: the port to listen on, 41325 by default.
- `--bind <address>`: the address to listen on; every IPv4 interface by default.
- `--name <name>`: the display name devices see (saved). The host name by default.
- `--pairing` / `--open`: require a pairing code for new devices, or let any device on the
  network connect (saved).
- `--no-bonjour`: don't advertise `_mmserver._tcp` over Bonjour.
- `--reindex`: re-read every file's metadata in the background.
- `-v`, `--verbose`: log requests and scans.

Anything in a shared folder the server can't read is treated as not there, and the server
prints which paths failed. Symbolic links are never followed, wherever they point: to share a
drive or another folder, add it as a shared folder of its own.

## Desktop app

Download the installer for your platform from [GitHub Releases](https://github.com/milesegan/minimoon-media-server/releases):

- **macOS:** Open the DMG and drag **MiniMoon Media Server** to Applications (supports both Apple silicon and Intel Macs).
- **Windows:** Run `MiniMoon-Media-Server-setup.exe` (64-bit).

The desktop app runs the server in-process. Use it to manage shared folders, pause sharing,
change the server name, configure sleep prevention, and pair or revoke devices. Release builds
check GitHub at launch. **Check for updates** runs the same check on demand. When a newer
version is available, **View release** opens GitHub to download and install it manually.

### Experimental signed updates

The desktop app can optionally use [self_update](https://github.com/jaemk/self_update).
An enabled release offers **Install update** when a matching archive exists. Installation
replaces the app on disk. **Restart now** becomes available when playback is idle. The
server shuts down before relaunching. Normal builds, debug runs, releases without a
matching archive, and installs without write access can still use **View release**.

To try the update path locally without publishing anything or changing your installed app,
run the loopback tests from the repository root.

```sh
cargo test --locked -p minimoon-media-server-gui --features self-update updates::signed
```

To opt the release workflow in, generate a dedicated signing key **once**, outside the
repository. Keep a secure backup. A new key cannot update clients that trust the old one.

```sh
umask 077
cargo install --locked zipsign --version 0.3.0
zipsign gen-key minimoon.key minimoon.pub
```

Set the GitHub Actions **secret** `MINIMOON_UPDATE_PRIVATE_KEY` to the single-line
base64 encoding of the raw private key file, then set the **variable**
`MINIMOON_UPDATE_PUBLIC_KEY` to the single-line base64 encoding of the raw public key.
Only the public key is embedded in the app. The first enabled release needs a manual
install. Subsequent tagged releases include signed, versioned archives alongside the DMG
and Windows installer. The release job verifies both before publication.

macOS replaces the universal, notarized app bundle and verifies its code signature and
bundle identifier before swapping. Windows replaces the per-user executable and refreshes
the matching NSIS uninstall record. The updater does not request
administrator rights. Linux has no automated release job. For a user-owned Linux build,
set `MINIMOON_UPDATE_PUBLIC_KEY` at compile time and build the GUI with
`--release --features self-update`. Package the executable at the root of
`MiniMoon-Media-Server-<version>-<target-triple>.tar.gz` and sign the final filename with
`zipsign sign tar <archive> minimoon.key`. Use the normal build for distro packages.

### Building the desktop app

The desktop UI in `gui/` uses [Rune](https://github.com/anomalyco/rune), pinned to a Git
revision in `gui/Cargo.toml`. Use stable Rust and Cargo from the repository root.

```sh
cargo run -p minimoon-media-server-gui
cargo run -p minimoon-media-server-gui -- --data-dir ./test-data --port 0
cargo build --release -p minimoon-media-server-gui
cargo test --workspace
```

The CLI and desktop app share settings, an index and a port by default. Run one at a time
unless you give them separate data directories and ports. Plain `cargo build` and `cargo test`
at the root target the CLI and server library. Workspace tests also exercise Rune controls
headlessly and run the desktop commands against a temporary server.

Linux builds need OpenSSL development headers and pkg-config. Install libxkbcommon and
libwayland-client for the window, plus libxkbcommon-x11 for X11. The release workflow
packages a signed universal macOS app and a Windows installer built with NSIS.

## HTTP API

All routes are under `/v1`; see the spec for the full contract.

| Route | |
|---|---|
| `GET /v1/server` | Server id, name, auth mode, protocol version and features, shared folders, and the index's current ETags |
| `GET /v1/index[?view=files]` | The full index of every shared folder, or its file list |
| `GET /v1/items/{id}/content` | File bytes, with ranges, `If-Range` and `If-None-Match` |
| `GET /v1/items/{id}/art[?maxSize=N]` | The first embedded picture, optionally resized to JPEG |
| `GET /v1/items/{id}/lyrics` | Embedded lyrics as plain text |
| `GET /v1/events` | Server-Sent Events: `index-changed`, `folder-availability`, `shared-folders-changed` |
| `POST /v1/pair`, `POST /v1/pair/{id}/confirm` | Pairing (when pairing is on) |
| `GET /v1/items/{id}/content-url`, `GET /v1/c/{id}?…` | Signed media URLs for players that can't send headers |

## How it works

- **Settings** (`settings.json`): the server id, shared folders with their UUIDs, display names
  and volume mount points, bumped `rev` values, the last FSEvents event id, and pairing state.
  None of it can be rebuilt from the disks, so the file is never replaced silently.
- **Index** (`index.sqlite`): each shared folder's last published snapshot, with every file's
  metadata, reader version and read status. Deleting it loses nothing that the next scan
  doesn't read again; ids and `rev` values come back unchanged.
- **Scanning:** a full scan at startup and every 30 minutes, and a debounced rescan after file
  events. Before and after each walk the folder's volume is checked, so an unplugged drive
  never looks like deleted files. Anything a walk can't read is treated as not there, and a
  completed scan is published in one step, once the metadata of every new or changed file
  has been read.
- **`rev`:** a file written in place with its size and mtime unchanged (some taggers put the
  old mtime back) gets a new `rev` when the watcher reported the write and the file's ctime
  moved. On macOS the server runs its own FSEvents stream and resumes from the stored event id,
  so writes made while it was stopped are replayed. On Linux and Windows it uses the `notify`
  crate.
- **Metadata:** audio through `src/reader/audio.rs`, a read-only copy of the apps'
  `minimoon_tags` reading code over `lofty`; video through `src/reader/video/`, built on
  `matroska-demuxer`, `mp4-atom`, `scuffle-h265`, `h264-reader` and `scuffle-av1`. Reads run on
  worker threads with a time limit. Temporary failures are retried with backoff, and files read
  by an older reader version are re-read in the background.
- **Sleep:** while content is streaming, and for ten minutes after, the server holds an
  idle-sleep assertion on macOS and Windows.

## Library use

The desktop app embeds the server through `MediaServer`:

```rust
use minimoon_media_server::{LibraryOptions, MediaServer, ServerOptions};

let server = MediaServer::start(ServerOptions::new(LibraryOptions::new(data_dir))).await?;
let folder = server.library().add_shared_folder(path, None)?;
```

`Library` covers shared folders (add, rename, remove),
"Reindex everything" and per-folder status with error counts. `MediaServer` adds pausing,
pairing mode, paired devices and revocation, the display name and "Keep this computer awake".

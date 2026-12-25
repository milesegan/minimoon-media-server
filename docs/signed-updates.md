# Signed desktop updates

MiniMoon uses [self_update](https://github.com/jaemk/self_update) to install signed
archives from GitHub Releases. The [release workflow](../.github/workflows/release.yml)
builds the macOS and Windows installers, signs the update archives, and verifies both
archives before publication. The CLI does not update itself.

## Test an update locally

Run this from the repository root. The tests use a local HTTP server, a temporary
signing key and a disposable copy of the test executable. They exercise signature
verification, replacement and relaunch without changing your installed app.

```sh
cargo test --locked -p minimoon-media-server-gui --features self-update updates::signed
```

## Publish a release

This repository already has a signing key. Keep using it so existing installations
can verify new releases. Set the same version in both Cargo manifests and the lockfile,
then push a matching tag such as `v1.0.8` for version `1.0.8`.

The workflow embeds the public key in release builds. The private key is available
only to the archive signing step. The archive filename is part of the signature, so
keep the version and platform in the published filename.

## Configure a new signing identity

Only do this for a new distribution. Changing keys requires users who trust the old
key to install the new build manually. Generate the key pair once in a private
directory outside the repository and keep a secure backup.

```sh
umask 077
cargo install --locked zipsign --version 0.3.0
zipsign gen-key minimoon.key minimoon.pub
```

Configure these GitHub Actions values using the single-line base64 encoding of
each raw key file.

| Setting | Type | File |
| --- | --- | --- |
| `MINIMOON_UPDATE_PRIVATE_KEY` | Secret | `minimoon.key` |
| `MINIMOON_UPDATE_PUBLIC_KEY` | Variable | `minimoon.pub` |

## Platform details

- **macOS** verifies the code signature and bundle identifier before replacing
  the entire notarized universal app.
- **Windows** replaces the per-user executable and updates the matching NSIS
  uninstall entry. The updater does not request administrator rights.
- **Linux** has no automated release job. For a user-owned install, set
  `MINIMOON_UPDATE_PUBLIC_KEY` at compile time and build the GUI with
  `--release --features self-update`. Put the executable at the root of
  `MiniMoon-Media-Server-<version>-<target-triple>.tar.gz` and sign the final
  archive with `zipsign sign tar <archive> minimoon.key`. For distribution packages,
  leave the feature off and use the system package manager.

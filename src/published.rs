//! What the HTTP routes serve: an immutable view of the server's state, rebuilt whenever the
//! index or the shared folders change (spec §4, §5).
//!
//! The index of every shared folder is built here in both views with its weak ETag, so
//! `/v1/server` can advertise the ETags and `/v1/index` can answer `304` without touching the
//! database. Item routes look items up in [`Published::items`], which holds every indexed item:
//! anything else is answered as if it didn't exist (spec §8, enforcement).

use crate::ids::{digest_etag, folder_id, item_id};
use crate::index::{FileEntry, IndexStore, Snapshot};
use crate::reader::file_type;
use crate::settings::{AuthMode, PairedDevice, Settings, SharedFolderSettings};
use bytes::Bytes;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

/// One representation of the index: its JSON body and weak ETag.
#[derive(Debug)]
pub struct Representation {
    pub etag: String,
    pub plain_len: usize,
    pub gzip: Bytes,
}

impl Representation {
    pub fn plain_bytes(&self) -> std::io::Result<Vec<u8>> {
        use std::io::Read;
        let mut body = Vec::with_capacity(self.plain_len);
        flate2::read::GzDecoder::new(&self.gzip[..]).read_to_end(&mut body)?;
        Ok(body)
    }
}

/// Hash the uncompressed wire format while writing it directly to gzip.
struct BodyBuilder {
    encoder: GzEncoder<Vec<u8>>,
    hash: Sha256,
    len: usize,
}

impl BodyBuilder {
    fn new(prefix: &str) -> Self {
        let mut body = Self {
            encoder: GzEncoder::new(Vec::new(), flate2::Compression::fast()),
            hash: Sha256::new(),
            len: 0,
        };
        body.push(prefix);
        body
    }

    fn push(&mut self, json: &str) {
        self.hash.update(json.as_bytes());
        self.len += json.len();
        self.encoder
            .write_all(json.as_bytes())
            .expect("writing to memory");
    }

    fn finish(self) -> Representation {
        let mut gzip = self.encoder.finish().expect("writing to memory");
        gzip.shrink_to_fit();
        Representation {
            etag: digest_etag(&self.hash.finalize()),
            plain_len: self.len,
            gzip: gzip.into(),
        }
    }
}

/// The index in both views.
#[derive(Debug)]
pub struct IndexViews {
    pub full: Representation,
    pub files: Representation,
}

/// A shared folder as the routes see it.
#[derive(Clone, Debug)]
pub struct PublishedFolder {
    pub id: Uuid,
    pub name: String,
    /// Its volume is mounted and it has a published snapshot.
    pub available: bool,
    /// The folder on disk, as configured.
    pub root: PathBuf,
}

/// An item that may be served.
#[derive(Clone, Debug)]
pub struct ServedItem {
    pub folder: Uuid,
    pub path: Arc<str>,
    pub rev: u64,
}

/// What the pairing routes check.
#[derive(Clone, Debug, Default)]
pub struct AuthState {
    pub mode: AuthMode,
    pub devices: Vec<PairedDevice>,
    pub signing_key: Option<Vec<u8>>,
}

/// Everything the HTTP routes serve.
#[derive(Clone, Debug)]
pub struct Published {
    pub server_id: Uuid,
    pub name: String,
    pub folders: Arc<Vec<PublishedFolder>>,
    /// False while the last index no longer reflects folder access,
    /// or before the first successful publication.
    pub index_ready: bool,
    pub index: Arc<IndexViews>,
    pub items: Arc<HashMap<String, ServedItem>>,
    pub auth: Arc<AuthState>,
}

impl Published {
    /// Nothing published yet.
    pub fn empty(settings: &Settings) -> Self {
        Self {
            server_id: settings.server_id,
            name: settings.display_name(),
            folders: Arc::new(Vec::new()),
            index_ready: false,
            index: Arc::new(IndexViews {
                full: BodyBuilder::new(r#"{"folders":[],"items":[],"offline":[]}"#).finish(),
                files: BodyBuilder::new(r#"{"items":[],"offline":[]}"#).finish(),
            }),
            items: Arc::new(HashMap::new()),
            auth: Arc::new(auth_state(settings)),
        }
    }

    pub fn folder(&self, id: Uuid) -> Option<&PublishedFolder> {
        self.folders.iter().find(|folder| folder.id == id)
    }
}

/// The pairing state from the settings.
pub fn auth_state(settings: &Settings) -> AuthState {
    use base64::Engine;
    AuthState {
        mode: settings.auth,
        devices: settings.pairing.devices.clone(),
        signing_key: settings.pairing.signing_key.as_deref().and_then(|key| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(key)
                .ok()
        }),
    }
}

/// One shared folder's state, as the builder needs it.
pub struct FolderView<'a> {
    pub settings: &'a SharedFolderSettings,
    pub snapshot: Option<&'a Snapshot>,
    /// Its volume check passed.
    pub volume_ok: bool,
}

impl FolderView<'_> {
    /// Available to clients: mounted, and published at least once.
    pub fn available(&self) -> bool {
        self.volume_ok && self.snapshot.is_some()
    }
}

/// Splits an index path into its folder part and file name.
fn split_path(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(slash) => (&path[..slash], &path[slash + 1..]),
        None => ("", path),
    }
}

fn json_string(value: &str) -> String {
    serde_json::to_string(value).expect("strings serialize")
}

/// An item's JSON in the full view and in the file list.
fn item_json(
    id: &str,
    folder: Uuid,
    path: &str,
    record: &FileEntry,
    meta: Option<&str>,
    rev: u64,
) -> (String, String) {
    let (dir, name) = split_path(path);
    let file_type = file_type(name);
    let mtime = crate::scan::ns_to_ms(record.mtime_ns);
    let mut full = format!(
        "{{\"id\":{},\"sharedFolderId\":\"{folder}\",\"parentId\":{},\"name\":{},\"path\":{},\"kind\":\"{}\"",
        json_string(id),
        json_string(&folder_id(folder, dir)),
        json_string(name),
        json_string(path),
        file_type.kind.as_str(),
    );
    if let Some(mime) = file_type.mime {
        full.push_str(&format!(",\"mime\":{}", json_string(mime)));
    }
    full.push_str(&format!(
        ",\"size\":{},\"mtime\":{mtime},\"rev\":{rev}",
        record.size
    ));
    if let Some(meta) = meta {
        // `meta` is a JSON object; merge its members into the item.
        let inner = meta
            .trim()
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
            .unwrap_or("")
            .trim();
        if !inner.is_empty() {
            full.push(',');
            full.push_str(inner);
        }
    }
    full.push('}');
    let files = format!(
        "{{\"id\":{},\"sharedFolderId\":\"{folder}\",\"path\":{},\"size\":{},\"mtime\":{mtime},\"rev\":{rev}}}",
        json_string(id),
        json_string(path),
        record.size,
    );
    (full, files)
}

/// Builds what the routes serve from the settings and every folder's snapshot.
pub fn build(
    settings: &Settings,
    folders: &[FolderView<'_>],
    store: &IndexStore,
) -> anyhow::Result<Published> {
    let published_folders: Vec<PublishedFolder> = folders
        .iter()
        .map(|view| PublishedFolder {
            id: view.settings.id,
            name: view.settings.name.clone(),
            available: view.available(),
            root: view.settings.path.clone(),
        })
        .collect();

    let mut full = BodyBuilder::new(r#"{"folders":["#);
    let mut files = BodyBuilder::new(r#"{"items":["#);
    let mut first_dir = true;
    let mut offline = Vec::new();
    for view in folders {
        let folder = view.settings.id;
        if !view.available() {
            offline.push(folder.to_string());
        }
        let Some(snapshot) = view.snapshot else {
            continue;
        };
        if snapshot.is_empty() {
            continue;
        }
        // Every ancestor folder of every item, up to and including the shared folder.
        let mut dirs: BTreeSet<&str> = BTreeSet::new();
        dirs.insert("");
        for path in snapshot.keys() {
            let mut dir = split_path(path).0;
            while !dir.is_empty() && dirs.insert(dir) {
                dir = split_path(dir).0;
            }
        }
        for dir in dirs {
            let mut json = format!(
                "{{\"id\":{},\"sharedFolderId\":\"{folder}\"",
                json_string(&folder_id(folder, dir))
            );
            if dir.is_empty() {
                json.push_str(&format!(
                    ",\"name\":{},\"path\":\"\"}}",
                    json_string(&view.settings.name)
                ));
            } else {
                let (parent, name) = split_path(dir);
                json.push_str(&format!(
                    ",\"parentId\":{},\"name\":{},\"path\":{}}}",
                    json_string(&folder_id(folder, parent)),
                    json_string(name),
                    json_string(dir)
                ));
            }
            if !first_dir {
                full.push(",");
            }
            first_dir = false;
            full.push(&json);
        }
    }
    full.push(r#"],"items":["#);
    let count = folders
        .iter()
        .filter_map(|v| v.snapshot)
        .map(Snapshot::len)
        .sum();
    let mut served = HashMap::with_capacity(count);
    for view in folders {
        let Some(snapshot) = view.snapshot else {
            continue;
        };
        let folder = view.settings.id;
        store.visit_metadata(folder, snapshot, |path, record, meta| {
            if !served.is_empty() {
                full.push(",");
                files.push(",");
            }
            let rev = settings.rev(folder, path);
            let id = item_id(folder, path);
            let (item, file) = item_json(&id, folder, path, record, meta, rev);
            full.push(&item);
            files.push(&file);
            served.insert(
                id,
                ServedItem {
                    folder,
                    path: path.clone(),
                    rev,
                },
            );
        })?;
    }
    let suffix = format!(r#"],"offline":{}}}"#, serde_json::to_string(&offline)?);
    full.push(&suffix);
    files.push(&suffix);
    Ok(Published {
        server_id: settings.server_id,
        name: settings.display_name(),
        folders: Arc::new(published_folders),
        index_ready: true,
        index: Arc::new(IndexViews {
            full: full.finish(),
            files: files.finish(),
        }),
        items: Arc::new(served),
        auth: Arc::new(auth_state(settings)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{Change, FileRecord, Metadata, ReadStatus};
    use crate::volume::VolumeIdentity;
    use serde_json::Value;

    fn folder_settings(name: &str) -> SharedFolderSettings {
        SharedFolderSettings {
            id: Uuid::new_v4(),
            path: PathBuf::from("/music"),
            name: name.into(),
            volume: VolumeIdentity::default(),
        }
    }

    fn record(meta: Option<&str>) -> FileRecord {
        FileRecord {
            size: 10,
            mtime_ns: 1_710_000_000_123_999_999,
            ctime_ns: None,
            reader_version: 1,
            status: ReadStatus::Read,
            meta: Metadata::Replace(meta.map(String::from)),
        }
    }

    #[test]
    fn builds_both_views_with_folders_and_offline() {
        let mut settings = Settings::new();
        let music = folder_settings("Music");
        let movies = folder_settings("Movies");
        settings.shared_folders = vec![music.clone(), movies.clone()];
        settings.bump_rev(music.id, "Jazz/b.flac");
        let mut store = IndexStore::in_memory().unwrap();
        store
            .apply(
                music.id,
                &[
                    Change::Upsert(
                        "Jazz/a.flac".into(),
                        record(Some(
                            r#"{"audio":{"channels":2},"tags":{"compilation":false}}"#,
                        )),
                    ),
                    Change::Upsert("Jazz/b.flac".into(), record(None)),
                    Change::Upsert("Rock/c.flac".into(), record(None)),
                ],
                1,
            )
            .unwrap();
        let snapshots = store.load().unwrap();
        let snapshot = &snapshots[&music.id];
        let views = [
            FolderView {
                settings: &music,
                snapshot: Some(snapshot),
                volume_ok: true,
            },
            FolderView {
                settings: &movies,
                snapshot: None,
                volume_ok: true,
            },
        ];
        let published = build(&settings, &views, &store).unwrap();

        let body: Value =
            serde_json::from_slice(&published.index.full.plain_bytes().unwrap()).unwrap();
        assert_eq!(body["items"].as_array().unwrap().len(), 3);
        // The root, Jazz and Rock.
        assert_eq!(body["folders"].as_array().unwrap().len(), 3);
        // Movies has never been scanned: it's offline with no items.
        assert_eq!(body["offline"], serde_json::json!([movies.id.to_string()]));
        let a = &body["items"][0];
        assert_eq!(a["kind"], "audio");
        assert_eq!(a["mtime"], 1_710_000_000_123i64);
        assert_eq!(a["audio"]["channels"], 2);
        assert_eq!(a["rev"], 0);
        assert_eq!(body["items"][1]["rev"], 1);
        let root = body["folders"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["path"] == "")
            .unwrap();
        assert_eq!(root["name"], "Music");
        assert!(root.get("parentId").is_none());
        assert_eq!(a["parentId"], body["folders"][1]["id"]);

        let files: Value =
            serde_json::from_slice(&published.index.files.plain_bytes().unwrap()).unwrap();
        assert!(files.get("folders").is_none());
        assert_eq!(
            files["items"][0].as_object().unwrap().len(),
            6,
            "id, sharedFolderId, path, size, mtime, rev"
        );
        assert_eq!(files["offline"], body["offline"]);

        // Every indexed item is served.
        assert_eq!(published.items.len(), 3);
        let served = &published.items[a["id"].as_str().unwrap()];
        assert!(Arc::ptr_eq(
            &served.path,
            snapshot.first_key_value().unwrap().0
        ));
        for view in [&published.index.full, &published.index.files] {
            let bytes = view.plain_bytes().unwrap();
            assert_eq!(bytes.len(), view.plain_len);
            assert_eq!(crate::ids::weak_etag(&bytes), view.etag);
        }
        assert_ne!(published.index.full.etag, published.index.files.etag);
    }

    #[test]
    fn etags_follow_content_but_metadata_spares_the_file_list() {
        let mut settings = Settings::new();
        let music = folder_settings("Music");
        settings.shared_folders = vec![music.clone()];
        let mut store = IndexStore::in_memory().unwrap();
        let mut build_with = |meta: Option<&str>| {
            store
                .apply(
                    music.id,
                    &[Change::Upsert("a.flac".into(), record(meta))],
                    1,
                )
                .unwrap();
            let snapshots = store.load().unwrap();
            let snapshot = &snapshots[&music.id];
            let views = [FolderView {
                settings: &music,
                snapshot: Some(snapshot),
                volume_ok: true,
            }];
            let published = build(&settings, &views, &store).unwrap();
            (
                published.index.full.etag.clone(),
                published.index.files.etag.clone(),
            )
        };
        let (full_a, files_a) = build_with(None);
        let (full_b, files_b) = build_with(Some(r#"{"tags":{"title":"x"}}"#));
        assert_ne!(full_a, full_b);
        assert_eq!(files_a, files_b);
        let (full_c, _) = build_with(Some(r#"{"tags":{"title":"x"}}"#));
        assert_eq!(full_b, full_c);
    }

    #[test]
    fn an_empty_server_serves_an_empty_index() {
        let settings = Settings::new();
        let published = Published::empty(&settings);
        let body: Value =
            serde_json::from_slice(&published.index.full.plain_bytes().unwrap()).unwrap();
        assert_eq!(
            body,
            serde_json::json!({"folders": [], "items": [], "offline": []})
        );
        assert!(published.items.is_empty());
    }
}

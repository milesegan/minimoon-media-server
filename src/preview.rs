//! What the desktop app shows of the library: a few covers for each shared folder, and the title
//! and cover of whatever is playing. Everything here comes from the published snapshot and the
//! same art cache the HTTP routes use.

use crate::http::art;
use crate::ids::item_id;
use crate::index::Snapshot;
use crate::reader::{file_type, ItemKind};
use crate::scan::split_name;
use crate::settings::SharedFolderSettings;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// At most this many unreadable files are named.
pub const MAX_UNREADABLE: usize = 100;
/// Covers shown for one folder.
const COVERS: usize = 3;
/// Files tried for each folder: most libraries have art, and the rest shouldn't be read whole.
const ATTEMPTS: usize = 24;
/// No more files are tried after this long, on a slow drive.
const BUDGET: Duration = Duration::from_secs(8);
/// Enough for a 52-point cover on a 3x display.
const SIZE: u32 = 160;

/// A small decoded picture, `width * height * 4` bytes of opaque RGBA.
#[derive(Clone, PartialEq, Eq)]
pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Thumbnail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Thumbnail({}x{})", self.width, self.height)
    }
}

/// See [`Library::preview`](crate::Library::preview).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderPreview {
    /// Up to three different covers.
    pub covers: Vec<Thumbnail>,
    /// Files that are shared, but whose titles and covers couldn't be read.
    pub unreadable: Vec<String>,
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |slash| &path[..slash])
}

fn stem(name: &str) -> &str {
    name.rfind('.').map_or(name, |dot| &name[..dot])
}

fn kind(path: &str) -> ItemKind {
    file_type(split_name(path)).kind
}

/// The files directly inside a folder, in path order.
fn siblings<'a>(snapshot: &'a Snapshot, dir: &'a str) -> impl Iterator<Item = &'a Arc<str>> {
    let prefix = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let start: Arc<str> = prefix.as_str().into();
    snapshot
        .range(start..)
        .map(|(path, _)| path)
        .take_while(move |path| path.starts_with(&prefix))
        .filter(move |path| parent(path) == dir)
}

/// A picture that belongs to a file: one named after it, or its folder's cover.
pub(crate) fn cover_beside(snapshot: &Snapshot, path: &str) -> Option<Arc<str>> {
    let own = stem(split_name(path)).to_lowercase();
    let mut shared = None;
    for image in siblings(snapshot, parent(path))
        .take(2000)
        .filter(|path| kind(path) == ItemKind::Image)
    {
        let name = stem(split_name(image)).to_lowercase();
        if name == own || name.strip_suffix("-poster") == Some(own.as_str()) {
            return Some(image.clone());
        }
        if matches!(
            name.as_str(),
            "cover" | "folder" | "front" | "poster" | "album" | "albumart"
        ) {
            shared.get_or_insert_with(|| image.clone());
        }
    }
    shared
}

/// Files likely to have different covers: one song from each folder, and every video.
fn candidates(snapshot: &Snapshot) -> Vec<&Arc<str>> {
    let mut last_album = None;
    snapshot
        .keys()
        .filter(|path| match kind(path) {
            ItemKind::Audio => {
                let album = Some(parent(path));
                std::mem::replace(&mut last_album, album) != album
            }
            ItemKind::Video => true,
            _ => false,
        })
        .collect()
}

/// Up to three different covers from across a folder.
pub(crate) fn covers(
    snapshot: &Snapshot,
    mut read: impl FnMut(&str) -> Option<Thumbnail>,
) -> Vec<Thumbnail> {
    let candidates = candidates(snapshot);
    let mut deadline = None;
    let attempts = candidates.len().min(ATTEMPTS);
    let mut seen = Vec::new();
    let mut covers = Vec::new();
    for attempt in 0..attempts {
        if covers.len() == COVERS || deadline.is_some_and(|deadline| Instant::now() > deadline) {
            break;
        }
        // Spread the attempts over the whole folder, not just its first few albums.
        let path = candidates[attempt * candidates.len() / attempts];
        let cover =
            read(path).or_else(|| cover_beside(snapshot, path).and_then(|path| read(&path)));
        // Waking a sleeping drive takes most of the first read.
        deadline.get_or_insert_with(|| Instant::now() + BUDGET);
        let Some(cover) = cover else {
            continue;
        };
        let digest = Sha256::digest(&cover.rgba);
        if !seen.contains(&digest) {
            seen.push(digest);
            covers.push(cover);
        }
    }
    covers
}

pub(crate) fn thumbnail(
    data_dir: &Path,
    folder: &SharedFolderSettings,
    path: &str,
    rev: u64,
) -> Option<Thumbnail> {
    let jpeg = art::thumbnail(
        &data_dir.join(art::CACHE_DIR),
        &folder.path,
        &item_id(folder.id, path),
        path,
        rev,
        SIZE,
    )?;
    let image = image::load_from_memory(&jpeg).ok()?.into_rgba8();
    Some(Thumbnail {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    })
}

pub(crate) fn title(path: &str, meta: Option<&str>) -> String {
    meta.and_then(|meta| serde_json::from_str::<serde_json::Value>(meta).ok())
        .and_then(|meta| Some(meta.get("tags")?.get("title")?.as_str()?.trim().to_owned()))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| stem(split_name(path)).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{FileEntry, ReadStatus};

    fn snapshot(paths: &[&str]) -> Snapshot {
        let entry = FileEntry {
            size: 1,
            mtime_ns: 0,
            ctime_ns: None,
            reader_version: 0,
            status: ReadStatus::Read,
            meta: (),
        };
        paths
            .iter()
            .map(|path| (Arc::from(*path), entry.clone()))
            .collect()
    }

    fn flat(shade: u8) -> Thumbnail {
        Thumbnail {
            width: 1,
            height: 1,
            rgba: vec![shade, 0, 0, 255],
        }
    }

    #[test]
    fn covers_differ_and_skip_files_without_art() {
        let snapshot = snapshot(&[
            "A/1.mp3", "A/2.mp3", "B/1.mp3", "C/1.mp3", "D/1.mp3", "E/1.mp3", "F/1.mp3",
        ]);
        let mut read = Vec::new();
        let covers = covers(&snapshot, |path| {
            read.push(path.to_owned());
            match path {
                "B/1.mp3" => None,
                "A/1.mp3" | "C/1.mp3" => Some(flat(1)),
                other => Some(flat(other.as_bytes()[0])),
            }
        });
        assert_eq!(covers, [flat(1), flat(b'D'), flat(b'E')]);
        assert!(!read.contains(&"A/2.mp3".to_owned()), "{read:?}");
    }

    #[test]
    fn a_cover_beside_a_file_stands_in_for_its_own() {
        let snapshot = snapshot(&[
            "Album/01.flac",
            "Album/Folder.jpg",
            "Album/Scans/cover.jpg",
            "Films/Moon.mkv",
            "Films/Moon-poster.jpg",
            "Films/Sun.mkv",
            "top.mp3",
        ]);
        let beside = |path| cover_beside(&snapshot, path).map(|p| p.to_string());
        assert_eq!(beside("Album/01.flac").as_deref(), Some("Album/Folder.jpg"));
        assert_eq!(
            beside("Films/Moon.mkv").as_deref(),
            Some("Films/Moon-poster.jpg")
        );
        assert_eq!(beside("Films/Sun.mkv"), None);
        assert_eq!(beside("top.mp3"), None);
    }

    #[test]
    fn titles_fall_back_to_the_file_name() {
        let tagged = r#"{"tags":{"title":" Cello Suite No. 1 "}}"#;
        assert_eq!(title("a/01.flac", Some(tagged)), "Cello Suite No. 1");
        assert_eq!(title("a/Desert Road.mkv", Some("{}")), "Desert Road");
        assert_eq!(title("a/Desert Road.mkv", None), "Desert Road");
    }
}

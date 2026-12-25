//! Loads the pictures the window shows, a few folders and playing items at a time, on threads
//! that quitting doesn't wait for: a sleeping drive can take many seconds to answer.
use minimoon_media_server::{
    http::content::Playing,
    library::SharedFolderStatus,
    preview::{FolderPreview, Thumbnail},
    Library,
};
use rune::Pixels;
use std::{
    collections::HashMap,
    sync::{
        mpsc::{channel, Receiver, TryRecvError},
        Arc,
    },
    time::{Duration, Instant},
};
use uuid::Uuid;

/// While a folder keeps changing, its covers are looked for again at most this often.
const REFRESH: Duration = Duration::from_secs(15);
/// Reads at once. A drive that hangs holds up only its own.
const JOBS: usize = 4;

#[derive(Default)]
pub struct FolderArt {
    pub covers: Vec<Pixels>,
    /// Files that are shared without their details.
    pub unreadable: Vec<String>,
}

type Item = (Uuid, Arc<str>);

struct Loaded {
    changes: u64,
    at: Instant,
    art: Arc<FolderArt>,
}

struct Job<K, T> {
    key: K,
    result: Receiver<T>,
}

impl<K, T: Send + 'static> Job<K, T> {
    fn new(key: K, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (tx, result) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(work());
        });
        Self { key, result }
    }

    /// The finished work, or `None` when its thread died.
    fn poll(&self) -> Option<Option<T>> {
        match self.result.try_recv() {
            Ok(result) => Some(Some(result)),
            Err(TryRecvError::Disconnected) => Some(None),
            Err(TryRecvError::Empty) => None,
        }
    }
}

#[derive(Default)]
pub struct Covers {
    folders: HashMap<Uuid, Loaded>,
    playing: HashMap<Item, Option<Pixels>>,
    folder_jobs: Vec<Job<(Uuid, u64), Option<FolderPreview>>>,
    item_jobs: Vec<Job<Item, Option<Thumbnail>>>,
}

fn pixels(art: Thumbnail) -> Pixels {
    Pixels::from_rgba(art.width, art.height, art.rgba)
}

impl Covers {
    /// Collects what has loaded and starts on what's missing or out of date.
    pub fn update(
        &mut self,
        library: &Arc<Library>,
        folders: &[SharedFolderStatus],
        playing: &[Playing],
    ) {
        self.folder_jobs.retain(|job| {
            let Some(result) = job.poll() else {
                return true;
            };
            let (id, changes) = job.key;
            let preview = result.flatten().unwrap_or_default();
            let art = FolderArt {
                covers: preview.covers.into_iter().map(pixels).collect(),
                unreadable: preview.unreadable,
            };
            let loaded = Loaded {
                changes,
                at: Instant::now(),
                art: Arc::new(art),
            };
            self.folders.insert(id, loaded);
            false
        });
        // An unplugged folder keeps its covers; an emptied one doesn't.
        self.folders.retain(|id, _| {
            folders
                .iter()
                .any(|f| f.id == *id && (f.files > 0 || !f.available))
        });
        for f in folders.iter().filter(|f| f.available && f.files > 0) {
            let fresh = self
                .folders
                .get(&f.id)
                .is_some_and(|old| old.changes == f.changes || old.at.elapsed() < REFRESH);
            let loading = self.folder_jobs.iter().any(|job| job.key.0 == f.id);
            if fresh || loading || self.folder_jobs.len() >= JOBS {
                continue;
            }
            let (library, id) = (library.clone(), f.id);
            self.folder_jobs
                .push(Job::new((id, f.changes), move || library.preview(id)));
        }

        self.item_jobs.retain(|job| {
            let Some(result) = job.poll() else {
                return true;
            };
            self.playing
                .insert(job.key.clone(), result.flatten().map(pixels));
            false
        });
        let key = |p: &Playing| (p.folder, p.path.clone());
        self.playing
            .retain(|item, _| playing.iter().any(|p| key(p) == *item));
        for item in playing.iter().map(key) {
            let loading = self.item_jobs.iter().any(|job| job.key == item);
            if self.playing.contains_key(&item) || loading || self.item_jobs.len() >= JOBS {
                continue;
            }
            let library = library.clone();
            self.item_jobs
                .push(Job::new(item.clone(), move || library.art(item.0, &item.1)));
        }
    }

    pub fn folders(&self) -> HashMap<Uuid, Arc<FolderArt>> {
        self.folders
            .iter()
            .map(|(id, loaded)| (*id, loaded.art.clone()))
            .collect()
    }

    pub fn item(&self, playing: &Playing) -> Option<Pixels> {
        self.playing
            .get(&(playing.folder, playing.path.clone()))
            .cloned()
            .flatten()
    }
}

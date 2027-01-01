//! Background thumbnail decode worker and bounded GPU texture cache for the Library Hub.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::UNIX_EPOCH;

use egui::{ColorImage, TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::load_thumbnail;
use snaprkaps_annotate::mask::on_checks;

use crate::frame_preview::shrunk;
use crate::library_data::{LibraryItem, MediaKind};

const THUMB_MAX_DIM: u32 = 360;
const MAX_CACHED_THUMBS: usize = 96;

pub type ThumbKey = (PathBuf, u64, u64);

struct Done {
    key: ThumbKey,
    image: Option<ColorImage>,
}

pub struct ThumbPool {
    tx: Option<Sender<ThumbKey>>,
    rx: Receiver<Done>,
    in_flight: HashSet<ThumbKey>,
    cache: HashMap<ThumbKey, Option<TextureHandle>>,
    order: VecDeque<ThumbKey>,
}

impl ThumbPool {
    pub fn new(on_ready: impl Fn() + Send + 'static) -> Self {
        let (tx, job_rx) = channel::<ThumbKey>();
        let (done_tx, rx) = channel::<Done>();
        let _ = std::thread::Builder::new()
            .name("snaprkaps-thumbs".into())
            .spawn(move || {
                while let Ok(key) = job_rx.recv() {
                    let image = load_thumbnail(&key.0, THUMB_MAX_DIM)
                        .map(|img| shrunk(&on_checks(img), THUMB_MAX_DIM));
                    if done_tx.send(Done { key, image }).is_err() {
                        break;
                    }
                    on_ready();
                }
            });
        Self {
            tx: Some(tx),
            rx,
            in_flight: HashSet::new(),
            cache: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.in_flight.is_empty()
    }

    /// Drains completed decodes into egui textures; returns `true` if any texture updated.
    pub fn poll(&mut self, ctx: &egui::Context) -> bool {
        let mut updated = false;
        while let Ok(done) = self.rx.try_recv() {
            self.in_flight.remove(&done.key);
            let tex = done.image.map(|img| {
                let id = format!("lib-thumb:{}", done.key.0.display());
                ctx.load_texture(id, img, TextureOptions::LINEAR)
            });
            if !self.cache.contains_key(&done.key) {
                self.order.push_back(done.key.clone());
            }
            self.cache.insert(done.key, tex);
            while self.cache.len() > MAX_CACHED_THUMBS {
                if let Some(old) = self.order.pop_front() {
                    self.cache.remove(&old);
                } else {
                    break;
                }
            }
            updated = true;
        }
        updated
    }

    pub fn get_or_request(&mut self, item: &LibraryItem) -> Option<&TextureHandle> {
        if item.kind == MediaKind::Video {
            return None;
        }
        let secs = item
            .modified
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let key = (item.path.clone(), item.size_bytes, secs);
        if let Some(entry) = self.cache.get(&key) {
            return entry.as_ref();
        }
        if !self.in_flight.contains(&key) {
            if let Some(tx) = &self.tx {
                if tx.send(key.clone()).is_ok() {
                    self.in_flight.insert(key);
                }
            }
        }
        None
    }

    pub fn clear(&mut self) {
        self.cache.clear();
        self.order.clear();
        self.in_flight.clear();
    }
}

impl Drop for ThumbPool {
    fn drop(&mut self) {
        // Dropping `tx` closes the channel so the background worker thread exits cleanly.
        self.tx.take();
    }
}

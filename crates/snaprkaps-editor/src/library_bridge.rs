//! Host callbacks connecting the Offline Library Hub window (`snaprkaps-editor`) back to the
//! app's capture triggers, Explorer reveal, default launcher, and Windows Recycle Bin.

use std::path::{Path, PathBuf};
use std::sync::Arc;

pub type TrashFileFn = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;

#[derive(Clone)]
pub struct LibraryHost {
    pub folder: PathBuf,
    /// Clips have their own folder (Settings > Record); the library shows both.
    pub clips_folder: PathBuf,
    pub autosave_enabled: bool,
    pub new_capture: Arc<dyn Fn() + Send + Sync>,
    pub new_record: Arc<dyn Fn() + Send + Sync>,
    pub open_settings: Arc<dyn Fn() + Send + Sync>,
    pub reveal_in_explorer: Arc<dyn Fn(&Path) + Send + Sync>,
    pub open_external: Arc<dyn Fn(&Path) + Send + Sync>,
    pub trash_file: TrashFileFn,
    /// This host again from the settings as saved now.
    pub latest: Arc<dyn Fn() -> LibraryHost + Send + Sync>,
}

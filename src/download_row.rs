//! Row object: `DownloadItem` handle wrapping shared interior state.

use crate::download_store::{DownloadGroup, DownloadStatus};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Mutually exclusive structural role of a queue row.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DownloadRowRole {
    #[default]
    Plain,
    GalleryOwner,
    PlaylistOwner,
    Child,
}

type ItemListener = Rc<dyn Fn(&DownloadItem, &str)>;

struct Inner {
    id: Cell<u64>,
    url: RefCell<String>,
    referer: RefCell<String>,
    filename: RefCell<String>,
    dest_dir: RefCell<String>,
    status: Cell<DownloadStatus>,
    progress: Cell<f64>,
    detail: RefCell<String>,
    output_dir: RefCell<String>,
    scheduled_at: Cell<i64>,
    etag: RefCell<String>,
    last_modified: RefCell<String>,
    public_only: Cell<bool>,
    role: Cell<DownloadRowRole>,
    collection_file_id: RefCell<String>,
    gallery_file_path: RefCell<String>,
    gallery_file_count: Cell<u32>,
    gallery_files_done: Cell<u32>,
    gallery_url: RefCell<String>,
    error_log: RefCell<String>,
    group: RefCell<Option<DownloadGroup>>,
    handoff_captions: RefCell<Vec<crate::extension_server::Caption>>,
    listeners: RefCell<Vec<(Option<String>, ItemListener)>>,
}

#[derive(Clone)]
pub struct DownloadItem {
    inner: Rc<Inner>,
}

#[derive(Clone)]
pub struct WeakDownloadItem {
    inner: std::rc::Weak<Inner>,
}

impl WeakDownloadItem {
    pub fn upgrade(&self) -> Option<DownloadItem> {
        self.inner.upgrade().map(|inner| DownloadItem { inner })
    }
}

impl PartialEq for DownloadItem {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for DownloadItem {}

impl DownloadItem {
    pub fn downgrade(&self) -> WeakDownloadItem {
        WeakDownloadItem {
            inner: Rc::downgrade(&self.inner),
        }
    }

    pub fn new(id: u64, url: &str, filename: &str, dest_dir: &str) -> Self {
        Self {
            inner: Rc::new(Inner {
                id: Cell::new(id),
                url: RefCell::new(url.to_string()),
                referer: RefCell::new(String::new()),
                filename: RefCell::new(filename.to_string()),
                dest_dir: RefCell::new(dest_dir.to_string()),
                status: Cell::new(DownloadStatus::Queued),
                progress: Cell::new(0.0),
                detail: RefCell::new(String::new()),
                output_dir: RefCell::new(String::new()),
                scheduled_at: Cell::new(0),
                etag: RefCell::new(String::new()),
                last_modified: RefCell::new(String::new()),
                public_only: Cell::new(false),
                role: Cell::new(DownloadRowRole::Plain),
                collection_file_id: RefCell::new(String::new()),
                gallery_file_path: RefCell::new(String::new()),
                gallery_file_count: Cell::new(0),
                gallery_files_done: Cell::new(0),
                gallery_url: RefCell::new(String::new()),
                error_log: RefCell::new(String::new()),
                group: RefCell::new(None),
                handoff_captions: RefCell::new(Vec::new()),
                listeners: RefCell::new(Vec::new()),
            }),
        }
    }

    fn notify(&self, key: &str) {
        let listeners: Vec<ItemListener> = self
            .inner
            .listeners
            .borrow()
            .iter()
            .filter(|(filter, _)| filter.as_deref().is_none_or(|expected| expected == key))
            .map(|(_, listener)| Rc::clone(listener))
            .collect();
        for listener in listeners {
            listener(self, key);
        }
    }

    fn connect_key(&self, key: Option<&str>, f: impl Fn(&Self, &str) + 'static) {
        let filter = key.map(str::to_string);
        let listener: ItemListener = Rc::new(move |item, changed| f(item, changed));
        self.inner.listeners.borrow_mut().push((filter, listener));
    }

    pub fn connect_progress_notify(&self, f: impl Fn(&Self) + 'static) {
        self.connect_key(Some("progress"), move |item, _| f(item));
    }

    pub fn connect_status_notify(&self, f: impl Fn(&Self) + 'static) {
        self.connect_key(Some("status"), move |item, _| f(item));
    }

    pub fn connect_detail_notify(&self, f: impl Fn(&Self) + 'static) {
        self.connect_key(Some("detail"), move |item, _| f(item));
    }

    pub fn connect_filename_notify(&self, f: impl Fn(&Self) + 'static) {
        self.connect_key(Some("filename"), move |item, _| f(item));
    }

    pub fn connect_notify_local(&self, name: Option<&str>, f: impl Fn(&Self, &str) + 'static) {
        self.connect_key(name, f);
    }

    pub fn id(&self) -> u64 {
        self.inner.id.get()
    }
    pub fn set_id(&self, value: u64) {
        self.inner.id.set(value);
    }
    pub fn url(&self) -> String {
        self.inner.url.borrow().clone()
    }
    pub fn set_url(&self, value: impl Into<String>) {
        *self.inner.url.borrow_mut() = value.into();
    }
    pub fn referer(&self) -> String {
        self.inner.referer.borrow().clone()
    }
    pub fn set_referer(&self, value: impl Into<String>) {
        *self.inner.referer.borrow_mut() =
            crate::referrer::origin_only(&value.into()).unwrap_or_default();
    }
    pub fn filename(&self) -> String {
        self.inner.filename.borrow().clone()
    }
    pub fn set_filename(&self, value: impl Into<String>) {
        *self.inner.filename.borrow_mut() = value.into();
        self.notify("filename");
    }
    pub fn dest_dir(&self) -> String {
        self.inner.dest_dir.borrow().clone()
    }
    pub fn set_dest_dir(&self, value: impl Into<String>) {
        *self.inner.dest_dir.borrow_mut() = value.into();
    }
    pub fn status(&self) -> DownloadStatus {
        self.inner.status.get()
    }
    pub fn set_status(&self, value: DownloadStatus) {
        self.inner.status.set(value);
        if matches!(
            value,
            DownloadStatus::Done | DownloadStatus::Cancelled | DownloadStatus::Failed
        ) {
            self.inner.handoff_captions.borrow_mut().clear();
        }
        self.notify("status");
    }
    pub fn progress(&self) -> f64 {
        self.inner.progress.get()
    }
    pub fn set_progress(&self, value: f64) {
        self.inner.progress.set(value);
        self.notify("progress");
    }
    pub fn detail(&self) -> String {
        self.inner.detail.borrow().clone()
    }
    pub fn set_detail(&self, value: impl Into<String>) {
        *self.inner.detail.borrow_mut() = value.into();
        self.notify("detail");
    }
    pub fn output_dir(&self) -> String {
        self.inner.output_dir.borrow().clone()
    }
    pub fn set_output_dir(&self, value: impl Into<String>) {
        *self.inner.output_dir.borrow_mut() = value.into();
    }
    pub fn scheduled_at(&self) -> i64 {
        self.inner.scheduled_at.get()
    }
    pub fn set_scheduled_at(&self, value: i64) {
        self.inner.scheduled_at.set(value);
    }
    pub fn etag(&self) -> String {
        self.inner.etag.borrow().clone()
    }
    pub fn set_etag(&self, value: impl Into<String>) {
        *self.inner.etag.borrow_mut() = value.into();
    }
    pub fn last_modified(&self) -> String {
        self.inner.last_modified.borrow().clone()
    }
    pub fn set_last_modified(&self, value: impl Into<String>) {
        *self.inner.last_modified.borrow_mut() = value.into();
    }
    pub fn public_only(&self) -> bool {
        self.inner.public_only.get()
    }
    pub fn set_public_only(&self, value: bool) {
        self.inner.public_only.set(value);
    }
    pub fn role(&self) -> DownloadRowRole {
        self.inner.role.get()
    }
    pub fn set_role(&self, value: DownloadRowRole) {
        self.inner.role.set(value);
    }
    pub fn collection_file_id(&self) -> String {
        self.inner.collection_file_id.borrow().clone()
    }
    pub fn set_collection_file_id(&self, value: impl Into<String>) {
        *self.inner.collection_file_id.borrow_mut() = value.into();
    }
    pub fn gallery_file_path(&self) -> String {
        self.inner.gallery_file_path.borrow().clone()
    }
    pub fn set_gallery_file_path(&self, value: impl Into<String>) {
        *self.inner.gallery_file_path.borrow_mut() = value.into();
    }
    pub fn gallery_file_count(&self) -> u32 {
        self.inner.gallery_file_count.get()
    }
    pub fn set_gallery_file_count(&self, value: u32) {
        self.inner.gallery_file_count.set(value);
    }
    pub fn gallery_files_done(&self) -> u32 {
        self.inner.gallery_files_done.get()
    }
    pub fn set_gallery_files_done(&self, value: u32) {
        self.inner.gallery_files_done.set(value);
    }
    pub fn gallery_url(&self) -> String {
        self.inner.gallery_url.borrow().clone()
    }
    pub fn set_gallery_url(&self, value: impl Into<String>) {
        *self.inner.gallery_url.borrow_mut() = value.into();
    }
    pub fn error_log(&self) -> String {
        self.inner.error_log.borrow().clone()
    }
    pub fn set_error_log(&self, value: impl Into<String>) {
        *self.inner.error_log.borrow_mut() = value.into();
    }

    pub(crate) fn set_handoff_captions(&self, captions: Vec<crate::extension_server::Caption>) {
        *self.inner.handoff_captions.borrow_mut() = captions;
    }
    pub(crate) fn handoff_captions(&self) -> Vec<crate::extension_server::Caption> {
        self.inner.handoff_captions.borrow().clone()
    }
    pub(crate) fn referer_opt(&self) -> Option<String> {
        let referer = self.referer();
        (!referer.is_empty()).then_some(referer)
    }
    pub(crate) fn is_collection_parent(&self) -> bool {
        matches!(
            self.role(),
            DownloadRowRole::GalleryOwner | DownloadRowRole::PlaylistOwner
        )
    }
    pub fn is_gallery(&self) -> bool {
        self.role() == DownloadRowRole::GalleryOwner
    }
    pub fn set_is_gallery(&self, value: bool) {
        self.set_role(if value {
            DownloadRowRole::GalleryOwner
        } else if self.is_gallery() {
            DownloadRowRole::Plain
        } else {
            self.role()
        });
    }
    pub fn is_collection_owner(&self) -> bool {
        self.role() == DownloadRowRole::PlaylistOwner
    }
    pub fn set_is_collection_owner(&self, value: bool) {
        self.set_role(if value {
            DownloadRowRole::PlaylistOwner
        } else if self.is_collection_owner() {
            DownloadRowRole::Plain
        } else {
            self.role()
        });
    }
    pub fn is_collection_child(&self) -> bool {
        self.role() == DownloadRowRole::Child
    }
    pub fn set_is_collection_child(&self, value: bool) {
        self.set_role(if value {
            DownloadRowRole::Child
        } else if self.is_collection_child() {
            DownloadRowRole::Plain
        } else {
            self.role()
        });
    }
    pub(crate) fn group_id(&self) -> Option<u64> {
        self.inner.group.borrow().as_ref().map(DownloadGroup::id)
    }
    pub(crate) fn group_title(&self) -> Option<String> {
        self.inner
            .group
            .borrow()
            .as_ref()
            .map(|group| group.title().to_string())
    }
    pub(crate) fn group(&self) -> Option<DownloadGroup> {
        self.inner.group.borrow().clone()
    }
    pub(crate) fn set_group(&self, group: Option<DownloadGroup>) {
        *self.inner.group.borrow_mut() = group;
    }
    pub fn file_path(&self) -> std::path::PathBuf {
        std::path::Path::new(&self.dest_dir()).join(self.filename())
    }
    pub fn display_path(&self) -> std::path::PathBuf {
        let output_dir = self.output_dir();
        if output_dir.is_empty() {
            self.file_path()
        } else {
            std::path::Path::new(&output_dir).join(self.filename())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DownloadGroup, DownloadItem};
    use crate::download_store::DownloadStatus;

    #[test]
    fn referer_setter_stores_only_a_valid_source_origin() {
        let item = DownloadItem::new(7, "https://example.test/file", "File", "/tmp");
        item.set_referer("https://source.test/watch/private?token=secret#player".to_string());
        assert_eq!(item.referer(), "https://source.test/");
        item.set_referer("file:///etc/passwd".to_string());
        assert!(item.referer().is_empty());
    }

    #[test]
    fn collection_role_is_mutually_exclusive() {
        let item = DownloadItem::new(1, "https://example.com/collection", "Collection", "/tmp");
        item.set_is_gallery(true);
        item.set_is_collection_owner(true);
        assert!(!item.is_gallery());
        assert!(item.is_collection_owner());
        item.set_is_collection_child(true);
        assert!(!item.is_collection_owner());
        assert!(item.is_collection_child());
    }

    #[test]
    fn collection_metadata_accessors_read_without_cloning_the_group() {
        let item = DownloadItem::new(5, "https://example.com/child", "Child", "/tmp");
        item.set_group(DownloadGroup::try_new(42, "A collection"));
        assert_eq!(item.group_id(), Some(42));
        assert_eq!(item.group_title().as_deref(), Some("A collection"));
        item.set_group(None);
        assert_eq!(item.group_id(), None);
    }

    #[test]
    fn collection_parent_includes_gallery_and_video_owners_only() {
        let gallery = DownloadItem::new(1, "https://example.com/gallery", "Gallery", "/tmp");
        gallery.set_is_gallery(true);
        assert!(gallery.is_collection_parent());
        let playlist = DownloadItem::new(2, "https://example.com/playlist", "Playlist", "/tmp");
        playlist.set_is_collection_owner(true);
        assert!(playlist.is_collection_parent());
        let child = DownloadItem::new(3, "https://example.com/item", "Item", "/tmp");
        child.set_is_collection_child(true);
        assert!(!child.is_collection_parent());
    }

    #[test]
    fn handoff_captions_are_owned_by_one_row_and_are_not_shared_by_url() {
        let first = DownloadItem::new(1, "https://example.com/video.m3u8", "First", "/tmp");
        let second = DownloadItem::new(2, "https://example.com/video.m3u8", "Second", "/tmp");
        let caption = crate::extension_server::Caption {
            url: "https://subs.example.test/en.vtt?token=private".to_string(),
            headers: vec![("Authorization".to_string(), "Bearer private".to_string())],
            language: "en".to_string(),
            format: "vtt".to_string(),
        };
        first.set_handoff_captions(vec![caption.clone()]);
        assert_eq!(first.handoff_captions().len(), 1);
        assert!(second.handoff_captions().is_empty());
        first.set_status(DownloadStatus::Paused);
        assert_eq!(first.handoff_captions().len(), 1);
        first.set_status(DownloadStatus::Done);
        assert!(first.handoff_captions().is_empty());
        second.set_handoff_captions(vec![caption.clone()]);
        second.set_status(DownloadStatus::Cancelled);
        assert!(second.handoff_captions().is_empty());
        let failed = DownloadItem::new(3, "https://example.com/failed.m3u8", "Failed", "/tmp");
        failed.set_handoff_captions(vec![caption]);
        failed.set_status(DownloadStatus::Failed);
        assert!(failed.handoff_captions().is_empty());
    }
}

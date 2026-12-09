use std::ffi::OsStr;
use std::path::{Component, PathBuf};

/// Utility for collecting the canonical path components.
#[flux_rs::opaque]
#[flux_rs::refined_by(len: int, done:bool)]
pub(super) struct CanonicalPath<'path_buf> {
    /// If the user requested a canonical path, a reference to the `PathBuf` to
    /// write it to.
    path: Option<&'path_buf mut PathBuf>,
}

impl<'path_buf> CanonicalPath<'path_buf> {

    #[flux_rs::trusted]
    #[flux_rs::sig(fn(Option<&mut PathBuf>) -> CanonicalPath[0, false])]
    pub(super) fn new(path: Option<&'path_buf mut PathBuf>) -> Self {
        Self { path }
    }

    #[flux_rs::trusted]
    #[flux_rs::sig(fn(self: &mut CanonicalPath[@n, @dn], &OsStr) ensures self:CanonicalPath[n+1, dn])]
    pub(super) fn push(&mut self, one: &OsStr) {
        if let Some(path) = &mut self.path {
            path.push(one)
        }
    }

    #[flux_rs::trusted]
        #[flux_rs::sig(fn(self: &mut CanonicalPath[@n, @dn]) -> bool[true]
        requires  dn || n > 0
        ensures self: CanonicalPath[n - 1, dn])]
    pub(super) fn pop(&mut self) -> bool {
        if let Some(path) = &mut self.path {
            path.pop()
        } else {
            true
        }
    }

    /// The complete canonical path has been scanned. Set `path` to `None`
    /// so that it isn't cleared when `self` is dropped.
    
    #[flux_rs::trusted]
    #[flux_rs::sig(fn(self: &mut CanonicalPath[@n, @dn])
    ensures self: CanonicalPath[n, true])]
    pub(super) fn complete(&mut self) {
        // Replace "" with ".", since "" as a relative path is interpreted as
        // an error.
        if let Some(path) = &mut self.path {
            if path.as_os_str().is_empty() {
                path.push(Component::CurDir);
            }
            self.path = None;
        }
    }
}

impl<'path_buf> Drop for CanonicalPath<'path_buf> {
    
    #[flux_rs::trusted]
    fn drop(&mut self) {
        // If `self.path` is still `Some` here, it means that we haven't called
        // `complete()` yet, meaning the `CanonicalPath` is being dropped
        // before the complete path has been processed. In that case, clear
        // `path` to indicate that we weren't able to obtain a complete path.

        if let Some(path) = &mut self.path {
            path.clear();
            self.path = None;
        }
    }
}

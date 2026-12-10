use crate::filesystem::primitives::{OpenOptions, open_unchecked};
use std::ops::Deref;
use std::path::Component;
use std::{fmt, fs, io, mem};

use crate::filesystem::primitives::Path;
use crate::filesystem::primitives::OpenUncheckedError;




/// Several places in the code need to be able to handle either owned or
/// borrowed [`std::fs::File]`s. Cloning a `File` to let them always have an
/// owned `File` is expensive and fallible, so use this `struct` to hold either
/// one, and implement [`Deref`] to allow them to be handled in a uniform way.
///
/// This is similar to [`Cow`], except without the copy-on-write part ;-).
/// `Cow` requires a `Clone` implementation, which `File` doesn't have, and
/// most users of this type don't need copy-on-write behavior.
///
/// And, this type has the special `descend_to`, which just does an assignment,
/// but also some useful assertion checks.
///
/// [`Deref`]: std::ops::Deref
/// [`Cow`]: std::borrow::Cow
/// 


// 1. Tell Flux that std::fs::File is indexed by an integer (or custom sort) `id`
// Tag every File with a root index, meaning the start handle it was derived from
#[flux_rs::extern_spec(std::fs)]
#[flux::refined_by(id: int, root: int)]
struct File;

/// FLUX: Note 
/// false means borrowed
/// true means owned 
#[flux::refined_by(
    is_owned: bool, 
    obj_id: int,
    root: int
)]

pub(super) enum MaybeOwnedFile<'borrow> {
    #[flux::variant((&fs::File[@id, @root]) -> MaybeOwnedFile[false, id, root])]
    Borrowed(&'borrow fs::File),

    #[flux::variant((fs::File[@id,@root]) -> MaybeOwnedFile[true, id, root])]
    Owned(fs::File),
}





impl<'borrow> MaybeOwnedFile<'borrow> {
    /// Constructs a new `MaybeOwnedFile` which is not owned.
    
    /// FLUX: Note
    /// Returns a MaybeOwnedFile[false]
    /// Meaning the file is not owned
    #[flux::sig(fn (file: &fs::File[@id, @root]) -> MaybeOwnedFile[false, id, root])] 
    pub(super) fn borrowed(file: &'borrow fs::File) -> Self {
        Self::Borrowed(file)
    }

    /// Constructs a new `MaybeOwnedFile` which is owned.
    
    /// FLUX: Note
    /// Returns a MaybeOwnedFile[true]
    /// Meaning the file is owned 
    /// FLUX: Note End
    #[flux::sig(fn (file: fs::File[@id, @root]) -> MaybeOwnedFile[true, id, root])] 
    pub(super) fn owned(file: fs::File) -> Self {
        Self::Owned(file)
    }

    /// Set this `MaybeOwnedFile` to a new owned file which is from a subtree
    /// of the current file. Return a `MaybeOwnedFile` representing the
    /// previous state.
    
    /// FLUX: Note
    /// Requires :> `to` refers to a directory within the permitted subtree
    /// Ensures :>  `self` contains the value passed thorugh `to`
    /// Ensures :>  Returned value is the previous value of `self`
    /// FLUX: Note End
    #[flux::sig(fn(self: &strg MaybeOwnedFile[@old], MaybeOwnedFile[@new]) 
        -> MaybeOwnedFile[old] ensures self: MaybeOwnedFile[new])]
    pub(super) fn descend_to(&mut self, to: MaybeOwnedFile<'borrow>) -> Self {
        mem::replace(self, to)
    }

    /// Produce an owned `File`. This uses `open` on "." if needed to convert a
    /// borrowed `File` to an owned one.
    #[flux::sig(fn(MaybeOwnedFile[@owned, @id, @root], &OpenOptions) -> 
        Result<fs::File[id, root], io::Error>)]
    pub(super) fn into_file(self, options: &OpenOptions) -> io::Result<fs::File> {
        match self {
            Self::Owned(file) => Ok(file),
            Self::Borrowed(file) => {
                // The only situation in which we'd be asked to produce an owned
                // `File` is when there's a need to open "." within a directory
                // to obtain a new handle.
                open_unchecked_dot(file, Component::CurDir.as_ref(), options).map_err(Into::into)
            }
        }
    }
}

#[flux_rs::trusted]
#[flux::sig(fn(&fs::File[@id, @root], &Path, &OpenOptions) -> Result<fs::File[id, root], OpenUncheckedError>)]
pub(crate) fn open_unchecked_dot(
    start: &fs::File,
    path: &Path,
    options: &OpenOptions,
) -> Result<fs::File, OpenUncheckedError> {
    open_unchecked(start, path, options)
}

#[flux_rs::trusted]
#[flux::sig(fn(&fs::File[@id, @r], &Path, &OpenOptions)
    -> Result<fs::File{f: f.root == r}, OpenUncheckedError>)]
pub(crate) fn open_unchecked_child(start: &fs::File, path: &Path, options: &OpenOptions)
    -> Result<fs::File, OpenUncheckedError> {
    open_unchecked(start, path, options)
}

#[flux_rs::trusted]
#[flux::sig(fn(&fs::File[@a, @r], &fs::File[@b, r]))]
pub(crate) fn same_root(_dir: &fs::File, _start: &fs::File) {}


impl<'borrow> MaybeOwnedFile<'borrow> {
    #[flux::sig(fn(&MaybeOwnedFile[@o, @id, @r]) -> &fs::File[id, r])]
    pub(super) fn as_file(&self) -> &fs::File {
        match self {
            Self::Borrowed(file) => file,
            Self::Owned(file) => file,
        }
    }
}

impl<'borrow> Deref for MaybeOwnedFile<'borrow> {
    
    type Target = fs::File; 

    #[inline]
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(file) => file,
            Self::Owned(file) => file,
        }
    }
}

impl<'borrow> fmt::Debug for MaybeOwnedFile<'borrow> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.deref().fmt(f)
    }
}

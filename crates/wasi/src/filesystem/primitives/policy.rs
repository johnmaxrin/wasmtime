// Safety policy for wasmtime filesystem code. 

#![allow(dead_code)]

use super::open_parent::open_parent;
use super::{create_dir_unchecked, MaybeOwnedFile};
use std::ffi::OsStr;
use std::{io, path::Path};
use flux_rs::*;
use std::fs;

use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{Mode, OFlags};
use rustix::path::Arg;
use rustix::fs::openat;
use crate::p0::types::Fd;
use crate::p1::types::Fd as OtherFd;

use std::alloc::Allocator;
use std::alloc::Global;


flux_rs::defs !
{
    fn dir_ok(d: int) -> bool;
    fn path_ok(n: int) -> bool;
    fn path_effect_ok(d: int, n: int) -> bool {dir_ok(d) && path_ok(n)}


    // Containment Predicate
    // A file descriptor refers to an object beneath a sandbox root.
    fn beneath(file: int, root: int) -> bool;

    // Qualifiers
    local qualifier DoneorEq(a: int, b: int, f: bool) {f || a == b}
}

// FLUX EXTERN SPECS
#[flux_rs::extern_spec]
#[flux_rs::refined_by(is_some: bool)]
enum Option<T> {
    #[flux_rs::variant(Option<T>[false])]
    None,
    #[flux_rs::variant((T) -> Option<T>[true])]
    Some(T),
}

#[flux_rs::extern_spec]
impl<T> Vec<T> {
    #[flux_rs::sig(fn(usize) -> Vec<T>[0])]
    fn with_capacity(capacity: usize) -> Vec<T>;
}

#[flux_rs::extern_spec]
#[flux_rs::refined_by(len: int)]
struct Vec<T, A: Allocator = Global>;

#[flux_rs::extern_spec]
impl<T, A: Allocator> Vec<T, A> {
    #[flux_rs::sig(fn(&Vec<T, A>[@n]) -> usize[n])]
    fn len(&self) -> usize;

    #[flux_rs::sig(fn(self: &mut Vec<T, A>[@n]) -> Option<T>[n > 0]
        ensures self: Vec<T, A>[if n > 0 { n - 1 } else { 0 }])]
    fn pop(&mut self) -> Option<T>;
}

#[flux_rs::extern_spec]
impl<T, A: Allocator> Vec<T, A> {
    #[flux_rs::sig(fn(self: &mut Vec<T, A>[@n], T) ensures self: Vec<T, A>[n + 1])]
    fn push(&mut self, value: T);
}




// FLUX EXTERN SPECS END



/// FLUX: TRUST
/// Specification for `replace` function.
/// The state transition performed by std::mem::replace
/// The destination recevies the source value, and the old 
/// destination value is returned
/// FLUX: TRUST End
#[extern_spec(std::mem)]
#[flux::sig(fn<T>(dest: &mut T[@old], src: T[@new]) -> T[old] ensures dest: T[new])] 
fn replace<T>(dest: &mut T, src: T) -> T;


/// FLUX: TRUST
/// Specificaiton for `openat` function.
/// 
/// FLUX: TRUST End
/// 
// #[extern_spec(std::fs)]
// #[flux::refined_by(object_id: int)]
// struct File;

#[extern_spec(std::os::fd)]
#[flux::refined_by(object_id: int, root: int)]
struct OwnedFd;

#[extern_spec(std::os::fd)]
#[flux::refined_by(object_id: int, root: int)]
struct BorrowedFd<'fd>;


/// FLUX: TRUST
/// Opening "." relative to a directory handle returns
/// a new owned descriptor referring to the same directory.


#[extern_spec]
impl std::convert::From<OwnedFd> for std::fs::File {
    #[flux::sig(
    fn(owned_fd: OwnedFd[@id, @root]) -> std::fs::File[id, root] )]
    fn from(owned_fd: OwnedFd) -> std::fs::File;
}


// FLUX: NOTE
// Add open_cur_unchecked
// Opening "." gives a new handle to the same directory.




// FLUX_FS: TRUST
// Extern trust, openat
// Add here
// FLUX_FS: End









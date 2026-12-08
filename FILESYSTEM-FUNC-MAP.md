# Filesystem Function Map
Generated using Github Copilot

## Things done
- Spec for MaybeOwnedFile Struct
    - MaybeOwned enum with refinement
    - borrowed constructor
    - owned constructor
    - descend_to
        - Externt spec for mem::Repalce 
    - into_file
        - open_unchecked_dot



## 1. Verification Goal

Every filesystem operation relative to a preopened directory must resolve only
objects within that directory tree. Absolute paths and attempts to traverse
above the starting directory must fail. Symlink expansion, trailing path
components, and concurrent directory renames must not weaken that boundary.

**Status legend:** **Mapped** means the implementation and its role in the
containment boundary have been traced. **Trusted** identifies a Flux
assumption that requires separate justification; it is not a proof result.

## 2. Call Flow

```text
WASI Dir operation
  -> primitives::{open, stat, create_dir, ...}
     -> platform fast path, when available
     -> manually::{open, stat} fallback
        -> Context component-by-component resolution
           -> open_unchecked only after containment is established
```

Operations that act on a final directory entry use `open_parent` first. It
resolves the parent within the sandbox, then invokes an unchecked OS operation
on the returned basename without following that basename's symlink.

## 3. Public Containment Entry Points

| File | Function | Role | Status |
| ---- | -------- | ---- | ------ |
| `filesystem.rs` | `Dir::create_directory` | Checks directory write permission and converts the descriptor to `SbxDir` before dispatching to `create_dir`. | Mapped |
| `primitives/mod.rs` | `open` | Primary sandboxed open. Uses a platform fast path when supported, otherwise manual resolution. | Mapped |
| `primitives/mod.rs` | `stat` | Sandboxed metadata lookup with a single-component no-follow fast path, platform fast path, and manual fallback. | Mapped |
| `primitives/mod.rs` | `read_link` | Resolves the parent in the sandbox, reads the final link without following it, and rejects absolute link targets. | Mapped |
| `primitives/mod.rs` | `create_dir` | Strips trailing separators, resolves a sandboxed parent through `open_parent_c`, then creates the returned basename. | Mapped |
| `primitives/mod.rs` | `hard_link` | Resolves both parents before linking their unchecked basenames. | Mapped |
| `primitives/mod.rs` | `rename` | Resolves both parents; preserves trailing-slash directory requirements without following an escaping symlink. | Mapped |
| `primitives/mod.rs` | `remove_file` | Resolves the parent before removing the unchecked basename. | Mapped |
| `primitives/mod.rs` | `remove_dir` | Handles trailing slashes safely, then resolves the parent before removing the unchecked basename. | Mapped |
| `primitives/mod.rs` | `symlink`, `symlink_file`, `symlink_dir` | Reject absolute targets and resolve the new link's parent before creating it. | Mapped |

## 4. Manual Path Resolution

| File | Function | Role | Status |
| ---- | -------- | ---- | ------ |
| `primitives/manually/open.rs` | `open` | Initializes symlink accounting and invokes `internal_open`. | Mapped |
| `primitives/manually/open.rs` | `internal_open` | Rejects empty, rooted, and prefixed paths; drives component resolution; reopens `.` when needed to preserve access checks. | Mapped |
| `primitives/manually/open.rs` | `stat` | Resolves components using the same `Context` machinery and returns metadata with requested final-link behavior. | Mapped |
| `primitives/manually/open.rs` | `Context::new` | Builds the reverse component worklist, records trailing-component semantics, and initializes the directory-handle stack. | Mapped |
| `primitives/manually/open.rs` | `Context::cur_dir` | Represents `.` as a no-op; final access validation occurs through `follow_with_dot`. | Mapped |
| `primitives/manually/open.rs` | `Context::parent_dir` | Pops a previously held parent handle. An empty stack is an escape attempt, so `..` cannot move above `start`. | Mapped |
| `primitives/manually/open.rs` | `Context::check_dot_access` | Verifies search access for manually handled `.` and `..` components. | Mapped |
| `primitives/manually/open.rs` | `Context::normal` | Opens one component without following it, records the previous directory handle, and dispatches symlink handling. | Mapped |
| `primitives/manually/open.rs` | `Context::symlink` | Reads one link target and sends it back through the component worklist. | Mapped |
| `primitives/manually/open.rs` | `Context::push_symlink_destination` | Adds a relative link target's components to the worklist and propagates trailing slash/dot requirements. | Mapped |
| `primitives/manually/open.rs` | `Context::stops_at_symlink` | Leaves only a final, non-trailing-slash symlink unresolved when `FollowSymlinks::No` is requested. | Mapped |
| `primitives/manually/open.rs` | `Context::maybe_last_component_symlink` | Either reports a final no-follow symlink or expands it. | Mapped |
| `primitives/manually/open.rs` | `should_emulate_o_path` | Detects `O_PATH` opens that require explicit symlink detection on Linux, Android, and FreeBSD. | Mapped |

## 5. Parent-and-Basename Operations

| File | Function | Role | Status |
| ---- | -------- | ---- | ------ |
| `primitives/open_parent.rs` | `open_parent` | Opens the parent directory through `open_dir` and returns one remaining basename for an unchecked operation. | Mapped |
| `primitives/open_parent.rs` | `split_parent` | Preserves `.` and trailing directory semantics while separating a non-`..` basename. | Mapped |
| `primitives/mod.rs` | `open_dir` | Calls sandboxed `open` with directory-only options. | Mapped |
| `primitives/unix/open_unchecked.rs` | `open_unchecked` | Performs an unsandboxed `openat`-style operation; it is safe only when called with a resolved sandboxed base. | Mapped |
| `primitives/windows/open_unchecked.rs` | `open_unchecked` | Performs the Windows equivalent and classifies directory and symlink results for the manual resolver. | Mapped |

## 6. Platform Fast Paths

| File | Function | Role | Status |
| ---- | -------- | ---- | ------ |
| `primitives/unix/linux.rs` | `open_fast` / `open_beneath` | Uses `openat2` with `RESOLVE_BENEATH` and `NO_MAGICLINKS`; converts an attempted escape to the sandbox error and falls back when unavailable. | Mapped |
| `primitives/unix/linux.rs` | `stat_fast` | Opens beneath the start directory using `O_PATH`, then obtains metadata. | Mapped |
| `primitives/unix/freebsd.rs` | `beneath_supported` | Detects whether FreeBSD's `RESOLVE_BENEATH` has the required `..` behavior. | Mapped |
| `primitives/unix/freebsd.rs` | `open_fast` | Uses `O_RESOLVE_BENEATH`; converts `NOTCAPABLE` to the sandbox escape error. | Mapped |
| `primitives/unix/freebsd.rs` | `remove_file_fast`, `remove_dir_fast`, `set_times_nofollow_fast`, `stat_fast`, `set_times_fast` | Use `RESOLVE_BENEATH` for supported non-open operations. | Mapped |

## 7. Path and Open Helpers

| File | Function | Role | Status |
| ---- | -------- | ---- | ------ |
| `primitives/open_options.rs` | `OpenOptions::{new, follow, dir_required}` | Configures access, final-symlink, and directory requirements consumed by all open paths. | Mapped |
| `primitives/unix/dir_utils.rs` | `path_requires_dir`, `path_has_trailing_dot`, `path_has_trailing_slash` | Recovers path syntax normalized away by `Path` when it affects lookup semantics. | Mapped |
| `primitives/unix/dir_utils.rs` | `strip_dir_suffix` | Removes trailing slashes for operations whose semantics differ from a trailing `/.`. | Mapped |
| `primitives/unix/dir_utils.rs` | `dir_options`, `readdir_options` | Produces directory-only open options, optionally requiring directory enumeration access. | Mapped |
| `primitives/windows/dir_utils.rs` | `path_requires_dir`, `path_has_trailing_dot`, `path_really_has_trailing_dot`, `path_has_trailing_slash` | Windows equivalents that account for both slash styles and Windows trailing-dot behavior. | Mapped |
| `primitives/windows/dir_utils.rs` | `dir_options` | Produces directory open options that disallow delete sharing, preventing rename/delete races beneath path-based Windows operations. | Mapped |

## 8. Flux Policy Boundary

| File | Item | Role | Status |
| ---- | ---- | ---- | ------ |
| `primitives/policy.rs` | `SbxDir`, `SbxName` | Refined wrappers intended to represent a sandbox directory and a validated final name. | Trusted |
| `primitives/policy.rs` | `dir_of_descriptor` | Declares that a supplied file descriptor is a sandbox directory. | Trusted |
| `primitives/policy.rs` | `open_parent_c` | Wraps `open_parent` and asserts refinements for its returned parent and basename. | Trusted |
| `primitives/policy.rs` | `create_dir_c` | Requires the directory/name refinement before calling `create_dir_unchecked`. | Trusted |

The trusted specifications above are the proof boundary for `create_dir`.
Their assumptions must be validated against preopen construction and
`open_parent`'s containment behavior.

## 9. Relevant Tests

| File | Coverage |
| ---- | -------- |
| `primitives/open_parent.rs` | `split_parent` handling for empty paths, trailing separators, `.`, `..`, and absolute paths. |
| `primitives/unix/dir_utils.rs` | Trailing slash/dot recognition and suffix stripping. |
| `primitives/windows/dir_utils.rs` | Windows slash, trailing dot, and suffix semantics. |
| `primitives/tests/fs.rs` | Filesystem operation behavior, including open options and symlink-sensitive cases. |

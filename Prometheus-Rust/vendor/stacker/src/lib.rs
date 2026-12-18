//! Offline replacement for the [`stacker`](https://crates.io/crates/stacker)
//! crate.
//!
//! `stacker::grow(size, f)` runs `f` on a new thread whose stack is at least
//! `size` bytes, which is exactly what the original does (it switches to an
//! allocated stack segment instead of a thread, but the observable behaviour —
//! "run this deeply recursive closure with a bigger stack" — is the same).
//!
//! This keeps the obfuscator's recursive-descent parser safe on deeply nested
//! Lua inputs without pulling in `psm`'s assembly/build-script chain.

use std::sync::Mutex;

/// Runs `f` with at least `stack_size` bytes of stack available.
pub fn grow<R, F>(stack_size: usize, f: F) -> R
where
    F: FnOnce() -> R + Send,
    R: Send,
{
    // Thread stacks below the libc minimum are pointless; clamp to 1 MiB.
    let size = stack_size.max(1 << 20);
    let slot = Mutex::new(Some(f));

    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .name("stacker-grow".into())
            .stack_size(size)
            .spawn_scoped(scope, || {
                let f = slot.lock().unwrap().take().expect("stacker::grow called twice");
                f()
            });

        match spawned {
            Ok(handle) => match handle.join() {
                Ok(value) => value,
                Err(payload) => std::panic::resume_unwind(payload),
            },
            // Could not spawn a thread at all (e.g. resource limits): fall back
            // to the caller's stack rather than failing the whole run.
            Err(_) => {
                let f = slot.lock().unwrap().take().expect("stacker::grow called twice");
                f()
            }
        }
    })
}

/// Bytes of stack believed to be left. The std-only build has no way to know,
/// so report a conservative "plenty" value.
pub fn remaining_stack() -> Option<usize> {
    Some(1 << 20)
}

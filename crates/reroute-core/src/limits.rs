//! How many files and sockets the process may hold open.
//!
//! macOS gives an app started from the Dock or the Finder 256. A proxy spends two on a
//! request, one to the client and one to the server, and keeps idle connections for a
//! while, so a page or an app that loads many things at once uses them all up. From then
//! on requests fail, and not in a way that says why: the system's name lookup needs a
//! socket too, and reports "no such host" when it cannot have one.

/// The most macOS accepts for a process whatever its own settings (`OPEN_MAX`), and far
/// more than a proxy for one person uses.
#[cfg(unix)]
const WANTED: libc::rlim_t = 10_240;

/// Raises the number of files the process may open, as far as the system allows. Leaves a
/// limit that is already higher alone.
#[cfg(unix)]
pub fn raise_open_files() {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid rlimit for getrlimit to fill in.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        let err = std::io::Error::last_os_error();
        tracing::warn!("could not read the limit on open files: {err}");
        return;
    }
    let wanted = WANTED.min(limit.rlim_max);
    if limit.rlim_cur >= wanted {
        return;
    }
    let previous = limit.rlim_cur;
    limit.rlim_cur = wanted;
    // SAFETY: `limit` is a valid rlimit, which setrlimit only reads.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        let err = std::io::Error::last_os_error();
        tracing::warn!("could not raise the limit on open files from {previous}: {err}");
    }
}

/// Windows has no such limit on sockets.
#[cfg(not(unix))]
pub fn raise_open_files() {}

/// Whether the process, or the whole system, cannot open another file right now. For
/// telling a name lookup that failed for want of a socket from a host that is not there.
#[cfg(unix)]
pub fn out_of_files() -> bool {
    std::fs::File::open("/dev/null")
        .err()
        .and_then(|err| err.raw_os_error())
        .is_some_and(|code| code == libc::EMFILE || code == libc::ENFILE)
}

#[cfg(not(unix))]
pub fn out_of_files() -> bool {
    false
}

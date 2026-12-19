//! What `phs serve upgrade` needs and Rust's standard library has no safe call for (Linux): the
//! engine replaces itself with the newer `phs` by `execve` in the same process, so the sites stay
//! its children. The few `unsafe` calls are here, behind safe functions; the engine itself
//! (apps/phs) keeps `forbid(unsafe_code)`.
//!
//! - [`leave_open`]: whether a descriptor stays open through `execve` (fcntl F_SETFD, POSIX);
//! - [`take_pipe`]: the new program takes a pipe it was left, by its number;
//! - [`Kept`]: a child started before the `execve`, known by its process number (waitpid, kill).
#![cfg(target_os = "linux")]

use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::raw::c_int;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

extern "C" {
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn kill(pid: c_int, sig: c_int) -> c_int;
}

const F_SETFD: c_int = 2;
const FD_CLOEXEC: c_int = 1;
const WNOHANG: c_int = 1;
const SIGKILL: c_int = 9;

/// `stay`: the descriptor is still open in the program `execve` starts; otherwise closed there,
/// as the standard library makes every one.
pub fn leave_open(fd: &impl AsRawFd, stay: bool) -> io::Result<()> {
    // SAFETY: F_SETFD changes one flag of a descriptor the caller holds open; no memory is touched
    let r = unsafe { fcntl(fd.as_raw_fd(), F_SETFD, if stay { 0 } else { FD_CLOEXEC }) };
    if r == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The pipe this program was left as descriptor `fd`, closed again in whatever it starts. Refused:
/// 0 to 2, and a number that is not an open pipe. Call once for a number, before the program has
/// opened a pipe of its own.
pub fn take_pipe(fd: RawFd) -> io::Result<File> {
    if fd <= 2 || !std::fs::read_link(format!("/proc/self/fd/{fd}"))?.to_string_lossy().starts_with("pipe:") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("descriptor {fd} is not a pipe left open")));
    }
    // SAFETY: the number is open (read above) and, by this function's contract, no one else in
    // this program owns it: it was left by the program before `execve`
    let f = unsafe { File::from_raw_fd(fd) };
    leave_open(&f, false)?;
    Ok(f)
}

/// A child of this process started before its `execve`. It is waited for once: after its end is
/// known the number is never used again (the system may give it to another process).
#[derive(Debug)]
pub struct Kept {
    pid: c_int,
    ended: Option<ExitStatus>,
}

impl Kept {
    /// The child numbered `pid`; an error when this process has no such child.
    pub fn new(pid: u32) -> io::Result<Kept> {
        let pid = c_int::try_from(pid).ok().filter(|p| *p > 1).ok_or(io::ErrorKind::InvalidInput)?;
        let mut k = Kept { pid, ended: None };
        k.try_wait()?;
        Ok(k)
    }

    pub fn id(&self) -> u32 {
        self.pid as u32
    }

    fn ask(&mut self, options: c_int) -> io::Result<Option<ExitStatus>> {
        while self.ended.is_none() {
            let mut st: c_int = 0;
            // SAFETY: `st` outlives the call; a positive pid names one child, or the call fails
            let r = unsafe { waitpid(self.pid, &mut st, options) };
            if r == self.pid {
                self.ended = Some(ExitStatus::from_raw(st));
            } else if r == 0 {
                return Ok(None);
            } else {
                let e = io::Error::last_os_error();
                if e.kind() != io::ErrorKind::Interrupted {
                    return Err(e);
                }
            }
        }
        Ok(self.ended)
    }

    /// How it ended, or None while it runs.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.ask(WNOHANG)
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        self.ask(0).map(|s| s.unwrap_or_default())
    }

    /// Ends it at once. One already waited for is left alone.
    pub fn kill(&mut self) -> io::Result<()> {
        if self.try_wait()?.is_some() {
            return Ok(());
        }
        // SAFETY: a child not yet waited for keeps its number, so this reaches it and no other
        if unsafe { kill(self.pid, SIGKILL) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::fd::IntoRawFd;
    use std::process::{Command, Stdio};

    #[test]
    fn a_child_known_by_its_number() {
        let c = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let mut k = Kept::new(c.id()).unwrap();
        assert_eq!(k.try_wait().unwrap(), None);
        k.kill().unwrap();
        assert_eq!(k.wait().unwrap().signal(), Some(9));
        // known once ended, and its number not used again
        assert_eq!(k.try_wait().unwrap().and_then(|s| s.signal()), Some(9));
        k.kill().unwrap();
        // not a child of this process
        for p in [0, 1, std::process::id(), u32::MAX] {
            assert!(Kept::new(p).is_err(), "{p}");
        }
    }

    #[test]
    fn a_pipe_taken_by_its_number() {
        let mut c = Command::new("/bin/echo").arg("hello").stdout(Stdio::piped()).spawn().unwrap();
        let out = c.stdout.take().unwrap();
        leave_open(&out, true).unwrap();
        let mut text = String::new();
        take_pipe(out.into_raw_fd()).unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "hello\n");
        c.wait().unwrap();
        let file = File::open("/proc/self/stat").unwrap();
        assert!(take_pipe(file.as_raw_fd()).is_err() && take_pipe(1).is_err() && take_pipe(99_999).is_err() && take_pipe(-1).is_err());
    }
}

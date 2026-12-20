use std::fs::File;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Utility,
    Unchanged,
}

#[cfg(target_vendor = "apple")]
pub fn lower_current_thread() -> Priority {
    let status =
        unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0) };
    if status == 0 {
        Priority::Utility
    } else {
        Priority::Unchanged
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn lower_current_thread() -> Priority {
    let tid = unsafe { libc::gettid() };
    let Ok(who) = libc::id_t::try_from(tid) else {
        return Priority::Unchanged;
    };
    let status = unsafe { libc::setpriority(libc::PRIO_PROCESS, who, 10) };
    if status == 0 {
        Priority::Utility
    } else {
        Priority::Unchanged
    }
}

#[cfg(windows)]
pub fn lower_current_thread() -> Priority {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
    };
    let status = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
    if status != 0 {
        Priority::Utility
    } else {
        Priority::Unchanged
    }
}

#[cfg(not(any(
    target_vendor = "apple",
    target_os = "linux",
    target_os = "android",
    windows
)))]
pub fn lower_current_thread() -> Priority {
    Priority::Unchanged
}

#[cfg(unix)]
pub fn sync_dir(dir: &Path) -> std::io::Result<()> {
    File::open(dir).and_then(|file| file.sync_all())
}

#[cfg(not(unix))]
pub fn sync_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::metadata(dir).map(|_| ())
}

pub fn sync_file(path: &Path) -> std::io::Result<()> {
    File::open(path).and_then(|file| file.sync_all())
}

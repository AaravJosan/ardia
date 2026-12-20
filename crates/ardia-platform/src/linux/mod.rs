use crate::{HostCapabilities, OsKind};

pub(crate) const fn os_kind() -> OsKind {
    OsKind::Linux
}

pub(crate) const fn capabilities() -> HostCapabilities {
    HostCapabilities::for_os(OsKind::Linux)
}

pub(crate) fn set_thread_role(role: crate::scheduling::ThreadRole) -> bool {
    use crate::scheduling::ThreadRole;
    let nice = unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) };
    let target = match role {
        ThreadRole::Interactive if nice == 0 => -2,
        ThreadRole::Utility if nice < 5 => 5,
        _ => return true,
    };
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, target) == 0 }
}

#[cfg(test)]
mod tests {
    use crate::{HostCapabilities, NativePlatformCapabilities, OsKind, conformance};

    #[test]
    fn linux_backend_reports_linux_capabilities() {
        assert_eq!(super::os_kind(), OsKind::Linux);
        assert_eq!(
            super::capabilities(),
            HostCapabilities::for_os(OsKind::Linux)
        );
        conformance::assert_capabilities_provider(&NativePlatformCapabilities);
    }
}

//! Disk and memory capacity readings.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    pub used_bytes: u64,
    pub total_bytes: u64,
}

/// Boot volume "/": used = total - available-to-user.
#[cfg(unix)]
pub(crate) fn read_disk() -> Option<Capacity> {
    // SAFETY: statvfs fully initialises the struct on success (rc == 0); we
    // only read it after checking rc, and the path is a valid NUL-terminated string.
    let st = unsafe {
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c"/".as_ptr(), &mut st) != 0 {
            return None;
        }
        st
    };
    let frsize = st.f_frsize as u64;
    let total = (st.f_blocks as u64).checked_mul(frsize)?;
    let avail = (st.f_bavail as u64).checked_mul(frsize)?;
    Some(Capacity { used_bytes: total.saturating_sub(avail), total_bytes: total })
}

#[cfg(not(unix))]
pub(crate) fn read_disk() -> Option<Capacity> {
    None
}

/// Total = hw.memsize; used = (active + wired + compressed) pages.
#[cfg(target_os = "macos")]
pub(crate) fn read_memory() -> Option<Capacity> {
    // SAFETY: sysctlbyname writes at most `len` bytes into `total` (a u64) and
    // the name is NUL-terminated; result only used when rc == 0 and len == 8.
    let total: u64 = unsafe {
        let mut total: u64 = 0;
        let mut len = std::mem::size_of::<u64>();
        let rc = libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&mut total as *mut u64).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        );
        if rc != 0 || len != 8 {
            return None;
        }
        total
    };
    // SAFETY: host_statistics64 fills `stats` (size given by `count` in
    // integer_t units) when it returns KERN_SUCCESS; mach_host_self is always valid.
    let stats = unsafe {
        let mut stats: libc::vm_statistics64 = std::mem::zeroed();
        let mut count = (std::mem::size_of::<libc::vm_statistics64>()
            / std::mem::size_of::<libc::integer_t>()) as libc::mach_msg_type_number_t;
        #[allow(deprecated)] // libc marks mach_host_self deprecated in favour of the mach2 crate
        let host = libc::mach_host_self();
        let rc = libc::host_statistics64(
            host,
            libc::HOST_VM_INFO64,
            (&mut stats as *mut libc::vm_statistics64).cast(),
            &mut count,
        );
        if rc != libc::KERN_SUCCESS {
            return None;
        }
        stats
    };
    // SAFETY: sysconf has no memory-safety preconditions.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if page <= 0 {
        return None;
    }
    let pages = u64::from(stats.active_count)
        + u64::from(stats.wire_count)
        + u64::from(stats.compressor_page_count);
    Some(Capacity { used_bytes: (pages * page as u64).min(total), total_bytes: total })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn read_memory() -> Option<Capacity> {
    None
}

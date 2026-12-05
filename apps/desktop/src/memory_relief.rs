//! Giving memory back while the launcher sits hidden (most of its life).

/// Returns freed heap pages to the OS. macOS's allocator keeps them for reuse
/// by default, and kept pages still count toward the app's footprint (what
/// Activity Monitor shows), so after dropping caches we ask it to let go.
pub fn return_freed_heap_pages() {
    #[cfg(target_os = "macos")]
    // SAFETY: a null zone means "all zones"; goal 0 means "as much as possible".
    unsafe {
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
}

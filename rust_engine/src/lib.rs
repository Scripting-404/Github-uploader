//! GitPulse v3.1 High-Speed Rust WebAssembly Engine
//! Zero external crate dependencies -> compiles to WASM in seconds!

#[no_mangle]
pub extern "C" fn alloc_buf(size: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn free_buf(ptr: *mut u8, size: usize) {
    if !ptr.is_null() && size > 0 {
        unsafe {
            drop(Vec::from_raw_parts(ptr, size, size));
        }
    }
}

/// Ultra-fast SIMD-friendly newline counter in Rust
#[no_mangle]
pub extern "C" fn count_lines_fast(ptr: *const u8, len: usize) -> usize {
    if ptr.is_null() || len == 0 {
        return 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let mut count = 1usize;
    for &b in slice {
        if b == b'\n' {
            count += 1;
        }
    }
    count
}

/// Fast byte-level junk file check for ZIP extraction
#[no_mangle]
pub extern "C" fn is_junk_path(ptr: *const u8, len: usize) -> u32 {
    if ptr.is_null() || len == 0 {
        return 1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    if bytes.ends_with(b"/")
        || bytes.starts_with(b"__MACOSX/")
        || bytes.ends_with(b".DS_Store")
        || bytes.ends_with(b"Thumbs.db")
    {
        1
    } else {
        0
    }
}

//! Optional GDeflate path, ported from Neptune-GDeflate (dudegio; GDeflate
//! integration by SomewhereHigh): compressed requests whose chunk is in a
//! verified offline pack are decoded on the card through DirectStorage
//! instead of by our zlib/BCPack decoders.
//!
//! Off unless `VICTORY_GDEFLATE_PACK` names a pack. The bridge
//! (`fx1-storage.dll`, built from Neptune's `tools/gdeflate/runtime.cpp`) and
//! Microsoft's `dstorage.dll` / `dstoragecore.dll` sit beside the pack, or in
//! `VICTORY_GDEFLATE_BRIDGE_DIR`. The bridge reads its own tuning switches
//! (`VICTORY_GDEFLATE_LANES`, `_BATCH_US`, `_BATCH_KIB`, `_WAIT_US`, `_LRU`,
//! `_SINGLE_SUBMIT`, `_FORCE_SHADER`).
//!
//! The bridge hashes the request's source bytes, looks the chunk up in the
//! pack, decodes it on the card and checks the decoded bytes against the
//! digest the pack recorded. Anything else (not in the pack, a busy lane, an
//! error) answers "not served" and the request goes on to the CPU decoders,
//! so a pack that covers part of the title is fine.
use std::cell::RefCell;
use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

use super::{HRESULT, Request};

/// `fx1_read_gdeflate(device, pack, source, stored, decoded, flags, dst, support)`:
/// 1 when the chunk was decoded on the card and verified, 0 when it was not
/// served (not in the pack, a busy lane), below 0 on an error.
type Read =
    unsafe extern "C" fn(*mut c_void, *const u16, *const u8, u32, u32, u32, *mut u8, *mut u32) -> i32;

struct Bridge {
    pack: Vec<u16>,
    read: Read,
}

static SERVED: AtomicU64 = AtomicU64::new(0);
static SERVED_BYTES: AtomicU64 = AtomicU64::new(0);
static NOT_SERVED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

fn bridge() -> Option<&'static Bridge> {
    static BRIDGE: OnceLock<Option<Bridge>> = OnceLock::new();
    BRIDGE
        .get_or_init(|| {
            let pack = std::env::var_os("VICTORY_GDEFLATE_PACK").filter(|p| !p.is_empty())?;
            let bridge = load(PathBuf::from(pack));
            match &bridge {
                Some(_) => tracing::info!("dstorage: GDeflate pack on, chunks it holds are decoded on the card"),
                None => tracing::warn!("dstorage: GDeflate pack or bridge unavailable, the CPU decoders do everything"),
            }
            bridge
        })
        .as_ref()
}

fn load(pack: PathBuf) -> Option<Bridge> {
    let pack = pack.canonicalize().ok()?;
    let dir = match std::env::var_os("VICTORY_GDEFLATE_BRIDGE_DIR").filter(|p| !p.is_empty()) {
        Some(dir) => PathBuf::from(dir).canonicalize().ok()?,
        None => pack.parent()?.to_owned(),
    };
    let search = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
    // DirectStorage's core first, from the bridge's folder, so the bridge's
    // `dstorage.dll` binds to the copy beside it.
    let core = wide(dir.join("dstoragecore.dll").as_os_str());
    // SAFETY: a null-terminated path; the module stays loaded for the process.
    if unsafe { LoadLibraryExW(core.as_ptr(), std::ptr::null_mut(), search) }.is_null() {
        tracing::warn!(error = %std::io::Error::last_os_error(), "dstorage: dstoragecore.dll not loaded");
        return None;
    }
    let dll = wide(dir.join("fx1-storage.dll").as_os_str());
    // SAFETY: as above.
    let handle = unsafe { LoadLibraryExW(dll.as_ptr(), std::ptr::null_mut(), search) };
    if handle.is_null() {
        tracing::warn!(error = %std::io::Error::last_os_error(), "dstorage: fx1-storage.dll not loaded");
        return None;
    }
    // SAFETY: a loaded module and a null-terminated name.
    let symbol = unsafe { GetProcAddress(handle, c"fx1_read_gdeflate".as_ptr().cast()) }?;
    // SAFETY: the bridge exports exactly this signature (runtime.cpp).
    let read: Read = unsafe { std::mem::transmute(symbol) };
    Some(Bridge { pack: wide(pack.as_os_str()), read })
}

/// Serves one compressed request from the pack. `None`: not served, decode
/// it on the CPU as before. `Some(result)`: the destination has the bytes
/// (or copying them in failed).
pub(super) fn serve(request: &Request, source: &[u8], flags: u32) -> Option<Result<(), HRESULT>> {
    let bridge = bridge()?;
    let size = request.destination_size;
    // The bridge's lanes take up to 4 MiB a request.
    if size == 0 || size > 4 << 20 {
        return None;
    }
    let device = victory_gpu::storage_device()?;
    thread_local! { static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
    SCRATCH.with_borrow_mut(|scratch| {
        scratch.resize(size as usize, 0);
        let mut support = 0u32;
        // SAFETY: the pack path is null-terminated, `source` and `scratch`
        // hold the sizes passed, and `device` is the host's live device.
        let status = unsafe {
            (bridge.read)(
                device,
                bridge.pack.as_ptr(),
                source.as_ptr(),
                request.source_size,
                size,
                flags,
                scratch.as_mut_ptr(),
                &mut support,
            )
        };
        if status != 1 {
            if status < 0 {
                let failed = FAILED.fetch_add(1, Ordering::Relaxed) + 1;
                if failed.is_power_of_two() {
                    tracing::warn!(hr = format_args!("{:#x}", status as u32), failed, "dstorage: GDeflate bridge error, CPU decoder used");
                }
            } else {
                NOT_SERVED.fetch_add(1, Ordering::Relaxed);
            }
            return None;
        }
        // Into the title's memory through the same path as a CPU decode, with
        // its write guards.
        let result = super::into_destination(request, size as usize, |out| {
            out.copy_from_slice(&scratch[..out.len()]);
            Ok(out.len())
        });
        let served = SERVED.fetch_add(1, Ordering::Relaxed) + 1;
        let bytes = SERVED_BYTES.fetch_add(u64::from(size), Ordering::Relaxed) + u64::from(size);
        if served.is_power_of_two() {
            tracing::info!(
                served,
                mb = bytes >> 20,
                not_served = NOT_SERVED.load(Ordering::Relaxed),
                failed = FAILED.load(Ordering::Relaxed),
                support,
                "dstorage: GDeflate chunks decoded on the card"
            );
        }
        Some(result)
    })
}

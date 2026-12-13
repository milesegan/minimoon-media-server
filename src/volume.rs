//! Volume identity and monitoring: detecting a shared folder whose drive is gone (spec §5,
//! "Unavailable shared folders"), identifying removable/external drives, and watching for drives
//! being mounted or unmounted.
//!
//! An unplugged drive or an unmounted network volume usually leaves an empty mount point behind
//! on the startup disk, so emptiness can't be trusted. Instead, when a folder is added the server
//! records the mount point of the volume it lives on, and before every scan it checks that the
//! folder is still on a volume mounted there. Device numbers aren't used, because macOS hands out
//! a different one when the same drive is mounted again.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Where a shared folder's volume is mounted and whether it's on a removable drive.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeIdentity {
    /// The mount point of the volume holding the folder, e.g. `/Volumes/Media`, or `/` for the
    /// root file system. Empty when it couldn't be determined.
    pub mount_point: String,
    /// Whether the volume lives on a removable or external drive (detected on macOS).
    #[serde(default)]
    pub removable: bool,
}

impl VolumeIdentity {
    /// The identity of the volume a folder is on now.
    pub fn of(path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            mount_point: mount_point(path)?,
            removable: is_removable(path).unwrap_or(false),
        })
    }
}

/// Whether `path` lives on a removable or external drive, when the OS can tell.
pub fn is_removable(path: &Path) -> Option<bool> {
    #[cfg(target_os = "macos")]
    {
        macos::is_removable(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// Watches for volumes being mounted, unmounted, or disconnected; dropping it stops monitoring.
///
/// On macOS this uses DiskArbitration so removable drives are noticed immediately instead of
/// waiting for the periodic volume check. On other platforms it's a no-op and the periodic check
/// handles mount changes.
pub struct VolumeMonitor {
    #[cfg(target_os = "macos")]
    inner: macos::Monitor,
}

impl VolumeMonitor {
    /// Starts monitoring volume changes, calling `on_change` on the monitor's own thread whenever
    /// a volume mounts, unmounts, or disappears.
    pub fn start(on_change: Box<dyn Fn() + Send + Sync + 'static>) -> anyhow::Result<Self> {
        #[cfg(target_os = "macos")]
        {
            Ok(Self {
                inner: macos::Monitor::start(on_change)?,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = on_change;
            Ok(Self {})
        }
    }
}

#[cfg(target_os = "macos")]
impl Drop for VolumeMonitor {
    fn drop(&mut self) {
        self.inner.stop();
    }
}

/// Why a shared folder is unavailable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// The folder doesn't exist or isn't a directory.
    Missing,
    /// The folder exists but can't be listed.
    Unreadable(String),
    /// The folder is now on a different volume: its own drive isn't mounted.
    WrongVolume { expected: String, found: String },
}

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "the folder is missing"),
            Self::Unreadable(error) => write!(f, "the folder can't be read: {error}"),
            Self::WrongVolume { expected, found } => write!(
                f,
                "the folder's volume isn't mounted (expected {expected}, found {found})"
            ),
        }
    }
}

/// Checks that a folder exists, can be listed, and is on the volume it was added on.
pub fn check(path: &Path, expected: &VolumeIdentity) -> Result<(), Unavailable> {
    let metadata = std::fs::metadata(path).map_err(|_| Unavailable::Missing)?;
    if !metadata.is_dir() {
        return Err(Unavailable::Missing);
    }
    std::fs::read_dir(path).map_err(|error| Unavailable::Unreadable(error.to_string()))?;
    if expected.mount_point.is_empty() {
        return Ok(());
    }
    let found = mount_point(path).map_err(|error| Unavailable::Unreadable(error.to_string()))?;
    if found != expected.mount_point {
        return Err(Unavailable::WrongVolume {
            expected: expected.mount_point.clone(),
            found,
        });
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn mount_point(path: &Path) -> std::io::Result<String> {
    use std::ffi::{CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: c_path is a valid NUL-terminated string and stat is a writable statfs.
    if unsafe { libc::statfs(c_path.as_ptr(), &mut stat) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: statfs fills f_mntonname with a NUL-terminated string.
    let name = unsafe { CStr::from_ptr(stat.f_mntonname.as_ptr()) };
    Ok(name.to_string_lossy().into_owned())
}

/// Walks up from the folder until the device number changes; the last directory on the
/// folder's device is its mount point.
#[cfg(all(unix, not(target_os = "macos")))]
fn mount_point(path: &Path) -> std::io::Result<String> {
    use std::os::unix::fs::MetadataExt;
    let path = path.canonicalize()?;
    let device = std::fs::metadata(&path)?.dev();
    let mut mount = path.as_path();
    while let Some(parent) = mount.parent() {
        if std::fs::metadata(parent)?.dev() != device {
            break;
        }
        mount = parent;
    }
    Ok(mount.to_string_lossy().into_owned())
}

/// On Windows the drive or UNC share prefix stands in for the mount point.
#[cfg(windows)]
fn mount_point(path: &Path) -> std::io::Result<String> {
    use std::path::Component;
    let path = path.canonicalize()?;
    Ok(match path.components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().to_string_lossy().into_owned(),
        _ => String::new(),
    })
}

/// Classifies a volume as removable or external from macOS `CFURL` volume properties.
///
/// External USB and Thunderbolt SSDs often report `removable = false` on macOS (because the media
/// doesn't leave its enclosure) while reporting `internal = false`; built-in SD card slots report
/// the opposite (`internal = true`, `removable = true`). Network shares report `local = false` and
/// aren't removable drives.
#[cfg(any(target_os = "macos", test))]
fn classify_removable(
    is_local: Option<bool>,
    is_internal: Option<bool>,
    is_removable: Option<bool>,
    is_ejectable: Option<bool>,
) -> Option<bool> {
    if is_local == Some(false) {
        return Some(false);
    }
    if is_removable == Some(true) || is_ejectable == Some(true) || is_internal == Some(false) {
        return Some(true);
    }
    if is_local.is_some()
        || is_internal.is_some()
        || is_removable.is_some()
        || is_ejectable.is_some()
    {
        return Some(false);
    }
    None
}

#[cfg(target_os = "macos")]
mod macos {
    use super::classify_removable;
    use anyhow::{bail, Result};
    use core_foundation::array::CFArrayRef;
    use core_foundation::base::{
        Boolean, CFAllocatorRef, CFGetTypeID, CFIndex, CFRelease, CFRetain, CFTypeRef,
    };
    use core_foundation::boolean::{CFBooleanGetTypeID, CFBooleanRef};
    use core_foundation::dictionary::{CFDictionaryGetValue, CFDictionaryRef};
    use core_foundation::runloop::{
        kCFRunLoopDefaultMode, CFRunLoopAddSource, CFRunLoopGetCurrent, CFRunLoopRef, CFRunLoopRun,
        CFRunLoopSourceContext, CFRunLoopSourceCreate, CFRunLoopSourceInvalidate,
        CFRunLoopSourceRef, CFRunLoopSourceSignal, CFRunLoopStop, CFRunLoopWakeUp,
    };
    use core_foundation::string::CFStringRef;
    use core_foundation::url::CFURLRef;
    use std::ffi::c_void;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::mpsc;
    use std::thread::JoinHandle;

    type OnChange = Box<dyn Fn() + Send + Sync + 'static>;

    #[allow(non_upper_case_globals)]
    mod cf {
        use super::*;

        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            pub static kCFURLVolumeIsLocalKey: CFStringRef;
            pub static kCFURLVolumeIsInternalKey: CFStringRef;
            pub static kCFURLVolumeIsRemovableKey: CFStringRef;
            pub static kCFURLVolumeIsEjectableKey: CFStringRef;

            pub fn CFBooleanGetValue(boolean: CFBooleanRef) -> Boolean;
            pub fn CFURLCreateFromFileSystemRepresentation(
                allocator: CFAllocatorRef,
                buffer: *const u8,
                buf_len: CFIndex,
                is_directory: Boolean,
            ) -> CFURLRef;
            pub fn CFURLCopyResourcePropertyForKey(
                url: CFURLRef,
                key: CFStringRef,
                property_value: *mut CFTypeRef,
                error: *mut CFTypeRef,
            ) -> Boolean;
        }
    }

    #[allow(non_upper_case_globals)]
    mod da {
        use super::*;

        pub type DASessionRef = *mut c_void;
        pub type DADiskRef = *mut c_void;
        pub type DADiskAppearedCallback = extern "C" fn(DADiskRef, *mut c_void);
        pub type DADiskDescriptionChangedCallback =
            extern "C" fn(DADiskRef, CFArrayRef, *mut c_void);
        pub type DADiskDisappearedCallback = extern "C" fn(DADiskRef, *mut c_void);

        #[link(name = "DiskArbitration", kind = "framework")]
        extern "C" {
            pub static kDADiskDescriptionMatchVolumeMountable: CFDictionaryRef;
            pub static kDADiskDescriptionWatchVolumePath: CFArrayRef;
            pub static kDADiskDescriptionVolumePathKey: CFStringRef;

            pub fn DASessionCreate(allocator: CFAllocatorRef) -> DASessionRef;
            pub fn DASessionScheduleWithRunLoop(
                session: DASessionRef,
                run_loop: CFRunLoopRef,
                run_loop_mode: CFStringRef,
            );
            pub fn DASessionUnscheduleFromRunLoop(
                session: DASessionRef,
                run_loop: CFRunLoopRef,
                run_loop_mode: CFStringRef,
            );
            pub fn DARegisterDiskAppearedCallback(
                session: DASessionRef,
                match_dict: CFDictionaryRef,
                callback: DADiskAppearedCallback,
                context: *mut c_void,
            );
            pub fn DARegisterDiskDescriptionChangedCallback(
                session: DASessionRef,
                match_dict: CFDictionaryRef,
                watch: CFArrayRef,
                callback: DADiskDescriptionChangedCallback,
                context: *mut c_void,
            );
            pub fn DARegisterDiskDisappearedCallback(
                session: DASessionRef,
                match_dict: CFDictionaryRef,
                callback: DADiskDisappearedCallback,
                context: *mut c_void,
            );
            pub fn DAUnregisterCallback(
                session: DASessionRef,
                callback: *mut c_void,
                context: *mut c_void,
            );
            pub fn DADiskCopyDescription(disk: DADiskRef) -> CFDictionaryRef;
        }
    }

    /// Reads a boolean volume resource property from `url`.
    fn bool_property(url: CFURLRef, key: CFStringRef) -> Option<bool> {
        let mut value: CFTypeRef = std::ptr::null();
        // SAFETY: `url` and `key` are valid CF objects, and `value` is a writable out pointer.
        let ok = unsafe {
            cf::CFURLCopyResourcePropertyForKey(url, key, &mut value, std::ptr::null_mut())
        };
        if ok == 0 || value.is_null() {
            return None;
        }
        // SAFETY: `value` was copied by CFURLCopyResourcePropertyForKey; we check its CFTypeID
        // before reading it as a CFBoolean and always release it.
        unsafe {
            let result = (CFGetTypeID(value) == CFBooleanGetTypeID())
                .then(|| cf::CFBooleanGetValue(value as CFBooleanRef) != 0);
            CFRelease(value);
            result
        }
    }

    pub fn is_removable(path: &Path) -> Option<bool> {
        let bytes = path.as_os_str().as_bytes();
        let len = CFIndex::try_from(bytes.len()).ok()?;
        // SAFETY: `bytes` is valid for `len` bytes.
        let url = unsafe {
            cf::CFURLCreateFromFileSystemRepresentation(std::ptr::null(), bytes.as_ptr(), len, 1)
        };
        if url.is_null() {
            return None;
        }
        // SAFETY: `url` is a valid CFURL and the keys are static CoreFoundation constants.
        unsafe {
            let local = bool_property(url, cf::kCFURLVolumeIsLocalKey);
            let internal = bool_property(url, cf::kCFURLVolumeIsInternalKey);
            let removable = bool_property(url, cf::kCFURLVolumeIsRemovableKey);
            let ejectable = bool_property(url, cf::kCFURLVolumeIsEjectableKey);
            CFRelease(url as CFTypeRef);
            classify_removable(local, internal, removable, ejectable)
        }
    }

    struct StopSignal {
        run_loop: CFRunLoopRef,
        source: CFRunLoopSourceRef,
    }
    // SAFETY: Both CF objects are retained for the lifetime of `StopSignal`; CFRunLoopSourceSignal
    // and CFRunLoopWakeUp are thread-safe.
    unsafe impl Send for StopSignal {}

    impl StopSignal {
        fn trigger(&self) {
            // SAFETY: Both handles are retained; signaling the source is sticky, so even if the
            // monitor thread hasn't entered CFRunLoopRun yet it will exit immediately once it does.
            unsafe {
                CFRunLoopSourceSignal(self.source);
                CFRunLoopWakeUp(self.run_loop);
            }
        }
    }

    impl Drop for StopSignal {
        fn drop(&mut self) {
            // SAFETY: Retained when constructed.
            unsafe {
                CFRelease(self.source as CFTypeRef);
                CFRelease(self.run_loop as CFTypeRef);
            }
        }
    }

    extern "C" fn stop_perform(_info: *const c_void) {
        // SAFETY: Always invoked on the monitor thread's own run loop.
        unsafe { CFRunLoopStop(CFRunLoopGetCurrent()) };
    }

    pub struct Monitor {
        stop_signal: Option<StopSignal>,
        thread: Option<JoinHandle<()>>,
    }

    impl Monitor {
        pub fn start(on_change: OnChange) -> Result<Self> {
            let (ready_tx, ready_rx) = mpsc::channel::<Result<StopSignal, String>>();
            let thread = std::thread::Builder::new()
                .name("mmp-volumes".into())
                .spawn(move || run(on_change, ready_tx))?;
            match ready_rx.recv() {
                Ok(Ok(stop_signal)) => Ok(Self {
                    stop_signal: Some(stop_signal),
                    thread: Some(thread),
                }),
                Ok(Err(message)) => {
                    let _ = thread.join();
                    bail!(message)
                }
                Err(_) => bail!("the volume monitor thread stopped before starting"),
            }
        }

        pub fn stop(&mut self) {
            let stop_signal = self.stop_signal.take();
            if let Some(stop_signal) = &stop_signal {
                stop_signal.trigger();
            }
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
            drop(stop_signal);
        }
    }

    fn run(on_change: OnChange, ready: mpsc::Sender<Result<StopSignal, String>>) {
        // SAFETY: DASessionCreate with a NULL allocator returns a new DASessionRef or NULL.
        let session = unsafe { da::DASessionCreate(std::ptr::null()) };
        if session.is_null() {
            let _ = ready.send(Err("can't create a DiskArbitration session".into()));
            return;
        }
        let mut stop_ctx = CFRunLoopSourceContext {
            version: 0,
            info: std::ptr::null_mut(),
            retain: None,
            release: None,
            copyDescription: None,
            equal: None,
            hash: None,
            schedule: None,
            cancel: None,
            perform: stop_perform,
        };
        // SAFETY: `stop_ctx` is a valid version-0 CFRunLoopSourceContext.
        let stop_source = unsafe { CFRunLoopSourceCreate(std::ptr::null(), 0, &mut stop_ctx) };
        if stop_source.is_null() {
            // SAFETY: `session` came from DASessionCreate.
            unsafe { CFRelease(session as CFTypeRef) };
            let _ = ready.send(Err("can't create a run loop stop source".into()));
            return;
        }
        let info = Box::into_raw(Box::new(on_change));
        // SAFETY: `session` and `stop_source` are valid, the callbacks and `info` stay valid until
        // unregistered and unscheduled below, and both handles in `StopSignal` are retained before
        // sending them across threads.
        unsafe {
            let run_loop = CFRunLoopGetCurrent();
            let context = info.cast::<c_void>();
            da::DARegisterDiskAppearedCallback(
                session,
                da::kDADiskDescriptionMatchVolumeMountable,
                appeared_callback,
                context,
            );
            da::DARegisterDiskDescriptionChangedCallback(
                session,
                da::kDADiskDescriptionMatchVolumeMountable,
                da::kDADiskDescriptionWatchVolumePath,
                changed_callback,
                context,
            );
            da::DARegisterDiskDisappearedCallback(
                session,
                da::kDADiskDescriptionMatchVolumeMountable,
                disappeared_callback,
                context,
            );
            da::DASessionScheduleWithRunLoop(session, run_loop, kCFRunLoopDefaultMode);
            CFRunLoopAddSource(run_loop, stop_source, kCFRunLoopDefaultMode);
            CFRetain(run_loop as CFTypeRef);
            CFRetain(stop_source as CFTypeRef);
            let _ = ready.send(Ok(StopSignal {
                run_loop,
                source: stop_source,
            }));
            CFRunLoopRun();
            CFRunLoopSourceInvalidate(stop_source);
            CFRelease(stop_source as CFTypeRef);
            da::DAUnregisterCallback(session, appeared_callback as *mut c_void, context);
            da::DAUnregisterCallback(session, changed_callback as *mut c_void, context);
            da::DAUnregisterCallback(session, disappeared_callback as *mut c_void, context);
            da::DASessionUnscheduleFromRunLoop(session, run_loop, kCFRunLoopDefaultMode);
            CFRelease(session as CFTypeRef);
            drop(Box::from_raw(info));
        }
    }

    fn notify(info: *mut c_void) {
        // SAFETY: `info` is the Box<OnChange> pointer that lives until the callbacks are
        // unregistered and the session is unscheduled.
        let on_change = unsafe { &*(info as *const OnChange) };
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(on_change));
    }

    extern "C" fn appeared_callback(disk: da::DADiskRef, info: *mut c_void) {
        // Only notify when the disk already has a mount path; otherwise changed_callback fires
        // once macOS mounts it.
        // SAFETY: `disk` is a valid DADiskRef for this callback.
        let mounted = unsafe {
            let desc = da::DADiskCopyDescription(disk);
            if desc.is_null() {
                false
            } else {
                let path = CFDictionaryGetValue(
                    desc,
                    da::kDADiskDescriptionVolumePathKey as *const c_void,
                );
                let mounted = !path.is_null();
                CFRelease(desc as CFTypeRef);
                mounted
            }
        };
        if mounted {
            notify(info);
        }
    }

    extern "C" fn changed_callback(_disk: da::DADiskRef, _keys: CFArrayRef, info: *mut c_void) {
        notify(info);
    }

    extern "C" fn disappeared_callback(_disk: da::DADiskRef, info: *mut c_void) {
        notify(info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_on_its_own_volume_is_available() {
        let dir = tempfile::tempdir().unwrap();
        let identity = VolumeIdentity::of(dir.path()).unwrap();
        assert!(!identity.mount_point.is_empty());
        assert_eq!(check(dir.path(), &identity), Ok(()));
    }

    #[test]
    fn a_folder_on_another_volume_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let identity = VolumeIdentity {
            mount_point: "/Volumes/Not Mounted".into(),
            removable: true,
        };
        assert!(matches!(
            check(dir.path(), &identity),
            Err(Unavailable::WrongVolume { .. })
        ));
    }

    #[test]
    fn a_missing_folder_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let identity = VolumeIdentity::of(dir.path()).unwrap();
        assert_eq!(
            check(&dir.path().join("gone"), &identity),
            Err(Unavailable::Missing)
        );
    }

    #[test]
    fn classifies_volume_properties() {
        // Internal startup SSD.
        assert_eq!(
            classify_removable(Some(true), Some(true), Some(false), Some(false)),
            Some(false)
        );
        // External USB/Thunderbolt SSD (fixed media inside an external enclosure).
        assert_eq!(
            classify_removable(Some(true), Some(false), Some(false), Some(false)),
            Some(true)
        );
        // Built-in SD card reader (internal bus, removable media).
        assert_eq!(
            classify_removable(Some(true), Some(true), Some(true), Some(true)),
            Some(true)
        );
        // Mounted disk image.
        assert_eq!(
            classify_removable(Some(true), None, Some(false), Some(true)),
            Some(true)
        );
        // Network volume (SMB/NFS).
        assert_eq!(
            classify_removable(Some(false), None, Some(false), Some(false)),
            Some(false)
        );
        assert_eq!(
            classify_removable(Some(false), Some(false), Some(false), Some(false)),
            Some(false)
        );
        // No properties returned.
        assert_eq!(classify_removable(None, None, None, None), None);
    }

    #[test]
    fn volume_identity_defaults_removable_to_false_for_old_settings() {
        let legacy: VolumeIdentity =
            serde_json::from_str(r#"{"mountPoint":"/Volumes/Media"}"#).unwrap();
        assert_eq!(
            legacy,
            VolumeIdentity {
                mount_point: "/Volumes/Media".into(),
                removable: false,
            }
        );
        let removable = VolumeIdentity {
            mount_point: "/Volumes/Media".into(),
            removable: true,
        };
        let json = serde_json::to_string(&removable).unwrap();
        assert_eq!(
            serde_json::from_str::<VolumeIdentity>(&json).unwrap(),
            removable
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn startup_volume_is_not_removable() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(is_removable(dir.path()), Some(false));
        let identity = VolumeIdentity::of(dir.path()).unwrap();
        assert!(!identity.removable);
    }

    #[test]
    fn volume_monitor_starts_and_stops_cleanly() {
        // Repeated immediate start/stop exercises the run-loop shutdown path even if stop() runs
        // before CFRunLoopRun() begins. In a restricted sandbox DiskArbitration may be unavailable,
        // which returns an error gracefully.
        for _ in 0..10 {
            if let Ok(monitor) = VolumeMonitor::start(Box::new(|| {})) {
                drop(monitor);
            }
        }
    }
}

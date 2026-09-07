//! Bounded recovery from a live, structurally verified game backend, never from
//! a process-memory search or a stale ACTIVE_SWAP_CHAIN pointer.
use super::*;

const MAX_ATTEMPTS: u8 = 3;
static RECOVERY: Mutex<Recovery> = Mutex::new(Recovery {
    object: 0,
    attempts: 0,
    next_attempt: None,
});

struct Recovery {
    object: usize,
    attempts: u8,
    next_attempt: Option<Instant>,
}

impl Recovery {
    fn begin(&mut self, object: usize, now: Instant) -> bool {
        if self.object != object {
            self.object = object;
            self.attempts = 0;
            self.next_attempt = None;
        }
        if self.attempts >= MAX_ATTEMPTS || self.next_attempt.is_some_and(|time| now < time) {
            return false;
        }
        self.attempts += 1;
        self.next_attempt = Some(now + OUTPUT_ENVIRONMENT_POLL_INTERVAL);
        true
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Baseline {
    known_sdr: bool,
    present_seen: bool,
    native_sdr: bool,
    blocked: bool,
    failed: bool,
    in_progress: bool,
    epoch: u64,
    attempts: u8,
    revision: usize,
    next_attempt: Option<Instant>,
    wait_logged: bool,
}

impl Baseline {
    fn ready(self) -> bool {
        self.known_sdr && self.present_seen && !self.failed && !self.blocked
    }

    fn observe_native(&mut self, native_actual: bool) {
        if !native_actual && !self.native_sdr {
            self.attempts = 0;
        }
        self.native_sdr = !native_actual;
    }

    pub(super) fn observe_external(&mut self, color_space: u32) -> bool {
        if self.known_sdr && !self.in_progress {
            return false; // The ordinary ownership state machine handles this.
        }
        let before = *self;
        self.epoch = self.epoch.wrapping_add(1);
        if self.in_progress {
            self.failed = true; // Do not claim a baseline during a competing call.
        }
        self.known_sdr = color_space == DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
        self.blocked = !self.known_sdr;
        *self != before
    }

    fn begin(&mut self, revision: usize, now: Instant) -> Option<u64> {
        if self.known_sdr || !self.native_sdr || self.failed || self.blocked || self.in_progress {
            return None;
        }
        if revision != self.revision {
            self.revision = revision;
            self.attempts = 0;
        }
        if self.attempts >= MAX_ATTEMPTS || self.next_attempt.is_some_and(|time| now < time) {
            return None;
        }
        self.attempts += 1;
        self.next_attempt = Some(now + OUTPUT_ENVIRONMENT_POLL_INTERVAL);
        self.in_progress = true;
        Some(self.epoch)
    }

    fn finish(&mut self, epoch: u64, succeeded: bool) -> bool {
        self.in_progress = false;
        if epoch != self.epoch || !succeeded || !self.native_sdr {
            self.failed = true;
            self.known_sdr = false;
        } else {
            self.known_sdr = true;
        }
        self.ready()
    }
}

pub(super) fn require_baseline_ready(object: *mut c_void) -> Result<(), String> {
    let states = swap_chain_states()
        .lock()
        .map_err(|_| "swap-chain state lock is poisoned")?;
    if let Some(baseline) = states
        .get(&(object as usize))
        .and_then(|state| state.late_baseline)
        && !baseline.ready()
    {
        return Err(format!(
            "late-captured swap chain {object:p} is not HDR-ready: known_sdr={}, present_seen={}, native_sdr={}, blocked={}, failed={}; awaiting a verified SDR baseline, not assuming the pre-attachment color space",
            baseline.known_sdr,
            baseline.present_seen,
            baseline.native_sdr,
            baseline.blocked,
            baseline.failed,
        ));
    }
    Ok(())
}

pub(super) unsafe fn observe_backend(object: *mut c_void, native_actual: bool) {
    if object.is_null() {
        return;
    }
    // This callback has a live reference owned by the game. The non-blocking
    // lock also rejects recursive COM/Overlay re-entry during validation.
    if unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_none()
        && let Ok(mut recovery) = RECOVERY.try_lock()
        && recovery.begin(object as usize, Instant::now())
    {
        log(format!(
            "LATE CAPTURE: attempting verified backend attachment: object={object:p}, attempt={}/{MAX_ATTEMPTS}, native_actual={native_actual}; no HDR override is permitted yet",
            recovery.attempts
        ));
        log_capture_status("backend observed an uncaptured swap chain");
        match unsafe { attach(object) } {
            Ok(()) => {
                SWAP_CHAIN_SEEN.store(true, Ordering::Release);
                let _ = note_active_swap_chain_reconfigured(object);
                log(format!(
                    "LATE CAPTURE: attached verified backend swap chain {object:p}; interface=IDXGISwapChain3, historical_color_space=unknown; waiting for an observed SDR submission or guarded SDR baseline before Present"
                ));
                unsafe { log_swap_chain_state(object, "late backend capture", true) };
            }
            Err(error) => log(format!(
                "LATE CAPTURE: attachment rejected for object={object:p}: {error}; attempt={}/{MAX_ATTEMPTS}; keep load_early=true and the explicit initializer; native behavior is retained",
                recovery.attempts
            )),
        }
    }
    if let Ok(mut states) = swap_chain_states().lock()
        && let Some(baseline) = states
            .get_mut(&(object as usize))
            .and_then(|state| state.late_baseline.as_mut())
    {
        baseline.observe_native(native_actual);
    }
}

/// Readability does not prove object lifetime: callers must separately own a
/// live backend or successful QueryInterface reference throughout this call.
pub(super) unsafe fn validate_vtable(
    object: *mut c_void,
    count: usize,
) -> Result<*mut *mut c_void, String> {
    if !object.cast::<usize>().is_aligned()
        || !unsafe { windows::range_is_readable(object, mem::size_of::<usize>()) }
    {
        return Err("COM object pointer is unaligned or unreadable".to_owned());
    }
    let table = unsafe { object_vtable(object) }?;
    let bytes = count
        .checked_mul(mem::size_of::<usize>())
        .ok_or("COM vtable size overflow")?;
    if !table.is_aligned() || !unsafe { windows::range_is_readable(table.cast(), bytes) } {
        return Err("COM interface vtable is unaligned, truncated or unreadable".to_owned());
    }
    for index in 0..count {
        // The full advertised interface was range-checked before reading slots.
        if !unsafe { windows::address_is_executable(*table.add(index)) } {
            return Err(format!("COM interface slot {index} is not executable"));
        }
    }
    Ok(table)
}

struct ComReference {
    object: *mut c_void,
    release: Release,
}

impl Drop for ComReference {
    fn drop(&mut self) {
        // One successful QI owns one reference. The game retains its original
        // reference, so dropping this temporary reference cannot destroy it.
        let _ = unsafe { (self.release)(self.object) };
    }
}

unsafe fn query_live(object: *mut c_void, iid: &Guid) -> Result<ComReference, String> {
    // Check IUnknown before calling any unobserved COM function.
    unsafe { validate_vtable(object, 3) }?;
    let query: QueryInterface = unsafe { vtable_function(object, 0) }?;
    let mut result_object = ptr::null_mut();
    let result = unsafe { query(object, iid, &mut result_object) };
    if result < 0 || result_object.is_null() {
        return Err(format!(
            "late QueryInterface failed: HRESULT=0x{:08X}, null={}",
            result as u32,
            result_object.is_null()
        ));
    }
    unsafe { validate_vtable(result_object, 3) }?;
    Ok(ComReference {
        object: result_object,
        release: unsafe { vtable_function(result_object, UNKNOWN_RELEASE_INDEX) }?,
    })
}

unsafe fn attach(object: *mut c_void) -> Result<(), String> {
    let base = unsafe { query_live(object, &IID_IDXGI_SWAP_CHAIN) }?;
    let modern = unsafe { query_live(object, &IID_IDXGI_SWAP_CHAIN3) }?;
    // Per-interface state is keyed by pointer in this observer. Do not silently
    // give aliases independent color-space owners; leave such wrappers native.
    if base.object != object || modern.object != object {
        return Err("queried swap-chain interfaces use different object addresses; late capture cannot safely unify this wrapper's ownership".to_owned());
    }
    let table = unsafe { validate_vtable(object, SWAP_CHAIN3_VTABLE_LEN) }?;
    let description = unsafe { swap_chain_description(object) }?;
    if !valid_description(
        &description,
        windows::window_belongs_to_current_process(description.output_window),
    ) {
        return Err(format!(
            "backend object is not a process-owned 10-bit flip-model HWND swap chain: format={}, buffers={}, effect={}, size={}x{}, hwnd={:p}",
            description.buffer_desc.format,
            description.buffer_count,
            description.swap_effect,
            description.buffer_desc.width,
            description.buffer_desc.height,
            description.output_window
        ));
    }
    if unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_some() {
        return Ok(()); // Creation won the race; do not reset its observed state.
    }
    // The shadow helper seeds unknown baseline under the installation lock
    // BEFORE publishing Present hooks, preserves the predecessor chain and
    // atomically refuses a changed vptr.
    unsafe { patch_swap_chain_checked(object, SWAP_CHAIN3_VTABLE_LEN, Some(table)) }
}

fn valid_description(description: &SwapChainDesc, process_owned: bool) -> bool {
    process_owned
        && description.buffer_desc.width != 0
        && description.buffer_desc.height != 0
        && description.buffer_desc.format == 24
        && description.buffer_count >= 2
        && matches!(description.swap_effect, 3 | 4)
}

pub(super) unsafe fn before_present(object: *mut c_void) {
    let revision = swap_chain_revision(object);
    let (epoch, ready_changed) = {
        let Ok(mut states) = swap_chain_states().lock() else {
            return;
        };
        let Some(state) = states.get_mut(&(object as usize)) else {
            return;
        };
        let Some(baseline) = &mut state.late_baseline else {
            return;
        };
        let before = baseline.ready();
        baseline.present_seen = true;
        // Do not submit even SDR normalization when Windows HDR is unavailable.
        // The ordinary output monitor reopens this path on a real HDR change.
        let output_hdr = !state.output_environment.probe_failed
            && state
                .output_environment
                .last_signature
                .is_some_and(|output| output.advanced_color.hdr_active);
        (
            if output_hdr {
                baseline.begin(revision, Instant::now())
            } else {
                None
            },
            before != baseline.ready(),
        )
    };
    if ready_changed {
        let _ = note_active_swap_chain_reconfigured(object);
    }
    let Some(epoch) = epoch else { return };
    let validation = unsafe { inspect_windowed_hdr_capabilities(object) };
    if !matches!(&validation, Ok(candidate) if candidate.eligible) {
        let reason = match validation {
            Ok(candidate) => candidate.details,
            Err(error) => error,
        };
        baseline_wait(object, &reason, false);
        return;
    }
    let setter = unsafe {
        load_object_function::<*mut c_void>(
            object,
            ShadowKind::SwapChain,
            SWAP_CHAIN_SET_COLOR_SPACE1_INDEX,
        )
    };
    if !setter
        .is_some_and(|function| unsafe { windows::address_is_in_module(function, "dxgi.dll") })
    {
        baseline_wait(
            object,
            "unobserved color-space history and a foreign SetColorSpace1 hook; refusing automatic baseline normalization",
            true,
        );
        return;
    }
    // The backend has returned native SDR and no emulation is allowed before
    // readiness. Establish P709 explicitly for this SDR frame, NOT as a claim
    // about the unknowable pre-attachment tag. Never submit PQ in recovery.
    let still_owned = swap_chain_states().lock().ok().is_some_and(|states| {
        states
            .get(&(object as usize))
            .and_then(|state| state.late_baseline)
            .is_some_and(|baseline| {
                baseline.epoch == epoch
                    && baseline.native_sdr
                    && !baseline.failed
                    && !baseline.blocked
            })
    });
    if !still_owned {
        baseline_wait(
            object,
            "baseline ownership or native SDR state changed during validation",
            true,
        );
        return;
    }
    let result = unsafe {
        set_color_space_without_observer(object, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709)
    };
    let succeeded = matches!(&result, Ok(hr) if *hr >= 0);
    let ready = if let Ok(mut states) = swap_chain_states().lock()
        && let Some(state) = states.get_mut(&(object as usize))
        && let Some(baseline) = &mut state.late_baseline
    {
        let ready = baseline.finish(epoch, succeeded);
        if ready {
            state.observed_color_space = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
        }
        ready
    } else {
        false
    };
    let _ = note_active_swap_chain_reconfigured(object);
    log(format!(
        "LATE CAPTURE: SDR baseline before Present: object={object:p}, requested=0 [G22/P709], result={result:?}, hdr_ready={ready}; {}",
        if ready {
            "baseline explicitly established; future HDR requests still require all ordinary checks"
        } else {
            "SAFETY: baseline failed or raced an external owner; windowed HDR remains disabled for this swap chain"
        }
    ));
}

fn baseline_wait(object: *mut c_void, reason: &str, blocked: bool) {
    let should_log = if let Ok(mut states) = swap_chain_states().lock()
        && let Some(baseline) = states
            .get_mut(&(object as usize))
            .and_then(|state| state.late_baseline.as_mut())
    {
        baseline.in_progress = false;
        baseline.blocked |= blocked;
        let first = !baseline.wait_logged;
        baseline.wait_logged = true;
        first
    } else {
        false
    };
    if should_log {
        log(format!(
            "LATE CAPTURE: baseline pending for object={object:p}: {reason}; no PQ submission or internal HDR override"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateWindowExW(
            ex_style: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: *mut c_void,
            menu: *mut c_void,
            instance: *mut c_void,
            parameter: *mut c_void,
        ) -> *mut c_void;
        fn DestroyWindow(window: *mut c_void) -> i32;
    }

    struct HiddenWindow(*mut c_void);

    impl HiddenWindow {
        fn new() -> Self {
            let class = "STATIC\0".encode_utf16().collect::<Vec<_>>();
            // Predefined class, no WS_VISIBLE, no global display changes.
            let window = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    class.as_ptr(),
                    0x80000000,
                    0,
                    0,
                    1280,
                    720,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            assert!(!window.is_null(), "test requires a private hidden HWND");
            Self(window)
        }
    }

    impl Drop for HiddenWindow {
        fn drop(&mut self) {
            let _ = unsafe { DestroyWindow(self.0) };
        }
    }

    #[repr(C)]
    struct MockChain {
        table: *mut *mut c_void,
        window: *mut c_void,
        refs: AtomicUsize,
        presents: AtomicUsize,
        sets: AtomicUsize,
        reject_modern: bool,
    }

    impl MockChain {
        fn leak(window: *mut c_void, reject_modern: bool) -> *mut c_void {
            // A separate allocation is needed by the shadow-cloning boundary checks.
            let table = unsafe { windows::allocate_read_write(4096) }
                .unwrap()
                .cast::<*mut c_void>();
            for index in 0..SWAP_CHAIN4_VTABLE_LEN {
                unsafe { *table.add(index) = mock_unsupported as *const () as *mut c_void };
            }
            for (index, function) in [
                (0, mock_query as *const ()),
                (2, mock_release as *const ()),
                (8, mock_present as *const ()),
                (11, mock_fullscreen as *const ()),
                (12, mock_desc as *const ()),
                (15, mock_output as *const ()),
                (18, mock_desc1 as *const ()),
                (38, mock_set as *const ()),
            ] {
                unsafe { *table.add(index) = function as *mut c_void };
            }
            Box::into_raw(Box::new(Self {
                table,
                window,
                refs: AtomicUsize::new(1),
                presents: AtomicUsize::new(0),
                sets: AtomicUsize::new(0),
                reject_modern,
            }))
            .cast()
        }
    }

    unsafe extern "system" fn mock_unsupported() -> HResult {
        -1
    }

    unsafe extern "system" fn mock_query(
        this: *mut c_void,
        iid: *const Guid,
        output: *mut *mut c_void,
    ) -> HResult {
        // Only test-owned live pointers are passed to these mock COM methods.
        let chain = unsafe { &*this.cast::<MockChain>() };
        unsafe { *output = ptr::null_mut() };
        if chain.reject_modern && unsafe { *iid } != IID_IDXGI_SWAP_CHAIN {
            return -1;
        }
        if swap_chain_vtable_len(unsafe { &*iid }).is_none() {
            return -1;
        }
        chain.refs.fetch_add(1, Ordering::AcqRel);
        unsafe { *output = this };
        0
    }

    unsafe extern "system" fn mock_release(this: *mut c_void) -> u32 {
        let chain = unsafe { &*this.cast::<MockChain>() };
        (chain.refs.fetch_sub(1, Ordering::AcqRel) - 1) as u32
    }

    unsafe extern "system" fn mock_present(
        this: *mut c_void,
        _interval: u32,
        _flags: u32,
    ) -> HResult {
        unsafe { &*this.cast::<MockChain>() }
            .presents
            .fetch_add(1, Ordering::AcqRel);
        0
    }

    unsafe extern "system" fn mock_set(this: *mut c_void, _space: u32) -> HResult {
        unsafe { &*this.cast::<MockChain>() }
            .sets
            .fetch_add(1, Ordering::AcqRel);
        0
    }

    unsafe extern "system" fn mock_fullscreen(
        _this: *mut c_void,
        fullscreen: *mut i32,
        _target: *mut *mut c_void,
    ) -> HResult {
        unsafe { *fullscreen = 0 };
        0
    }

    unsafe extern "system" fn mock_output(_this: *mut c_void, output: *mut *mut c_void) -> HResult {
        unsafe { *output = ptr::null_mut() };
        -1
    }

    unsafe extern "system" fn mock_desc(this: *mut c_void, desc: *mut SwapChainDesc) -> HResult {
        unsafe {
            *desc = SwapChainDesc {
                buffer_desc: ModeDesc {
                    width: 1280,
                    height: 720,
                    format: 24,
                    ..ModeDesc::default()
                },
                output_window: (*this.cast::<MockChain>()).window,
                buffer_count: 3,
                windowed: 1,
                swap_effect: 4,
                ..SwapChainDesc::default()
            }
        };
        0
    }

    unsafe extern "system" fn mock_desc1(_this: *mut c_void, desc: *mut SwapChainDesc1) -> HResult {
        unsafe {
            *desc = SwapChainDesc1 {
                width: 1280,
                height: 720,
                format: 24,
                buffer_count: 3,
                swap_effect: 4,
                ..SwapChainDesc1::default()
            }
        };
        0
    }

    #[test]
    fn existing_chain_is_attached_with_balanced_refs_real_hooks_and_unknown_baseline() {
        let window = HiddenWindow::new();
        let object = MockChain::leak(window.0, false);
        let chain = unsafe { &*object.cast::<MockChain>() };
        let root = chain.table;
        // Observing a backend alone must not enable recovery before the full
        // compatibility/behavior bundle explicitly authorizes it.
        unsafe { note_game_backend_swap_chain(object, false, false) };
        assert_eq!(unsafe { object_vtable(object) }.unwrap(), root);
        assert!(unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_none());
        unsafe { note_game_backend_swap_chain(object, false, true) };
        assert!(unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_some());
        assert_eq!(chain.refs.load(Ordering::Acquire), 1);
        assert_ne!(unsafe { object_vtable(object) }.unwrap(), root);
        assert!(require_baseline_ready(object).is_err());
        assert!(unsafe { request_managed_hdr_color_space(object, true) }.is_err());
        assert_eq!(chain.sets.load(Ordering::Acquire), 0);

        let set: SetColorSpace1 = unsafe { vtable_function(object, 38) }.unwrap();
        assert_eq!(unsafe { set(object, 0) }, 0);
        assert!(require_baseline_ready(object).is_err()); // Still no Present.
        let present: Present = unsafe { vtable_function(object, 8) }.unwrap();
        assert_eq!(unsafe { present(object, 1, 0) }, 0);
        assert_eq!(chain.presents.load(Ordering::Acquire), 1);
        assert_eq!(chain.sets.load(Ordering::Acquire), 1);
        assert!(require_baseline_ready(object).is_ok());

        let release: Release = unsafe { vtable_function(object, 2) }.unwrap();
        assert_eq!(unsafe { release(object) }, 0);
        assert!(unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_none());
        assert!(
            !swap_chain_states()
                .lock()
                .unwrap()
                .contains_key(&(object as usize))
        );
    }

    #[test]
    fn failed_interface_and_nonexecutable_slot_leave_chain_untouched_and_release_refs() {
        let window = HiddenWindow::new();
        for reject_modern in [true, false] {
            let object = MockChain::leak(window.0, reject_modern);
            let chain = unsafe { &*object.cast::<MockChain>() };
            let root = chain.table;
            if !reject_modern {
                unsafe { *root.add(8) = ptr::null_mut() };
            }
            assert!(unsafe { attach(object) }.is_err());
            assert_eq!(unsafe { object_vtable(object) }.unwrap(), root);
            assert_eq!(chain.refs.load(Ordering::Acquire), 1);
            assert!(unsafe { find_shadow_record(object, ShadowKind::SwapChain) }.is_none());
            assert!(
                !swap_chain_states()
                    .lock()
                    .unwrap()
                    .contains_key(&(object as usize))
            );
        }
    }

    #[test]
    fn changed_vtable_refuses_late_install_without_publishing_state() {
        let window = HiddenWindow::new();
        let object = MockChain::leak(window.0, false);
        let other = MockChain::leak(window.0, false);
        let expected = unsafe { object_vtable(other) }.unwrap();
        let root = unsafe { object_vtable(object) }.unwrap();
        assert!(
            unsafe { patch_swap_chain_checked(object, SWAP_CHAIN3_VTABLE_LEN, Some(expected)) }
                .is_err()
        );
        assert_eq!(unsafe { object_vtable(object) }.unwrap(), root);
        assert!(
            !swap_chain_states()
                .lock()
                .unwrap()
                .contains_key(&(object as usize))
        );
    }

    #[test]
    fn late_baseline_requires_sdr_present_and_success() {
        let mut baseline = Baseline::default();
        let now = Instant::now();
        assert!(!baseline.ready());
        assert_eq!(baseline.begin(1, now), None);
        baseline.observe_native(true);
        assert_eq!(baseline.begin(1, now), None);
        baseline.observe_native(false);
        baseline.present_seen = true;
        let epoch = baseline.begin(1, now).unwrap();
        assert!(!baseline.ready());
        assert!(baseline.finish(epoch, true));
        assert_eq!(baseline.begin(1, now), None);
    }

    #[test]
    fn failed_baseline_and_concurrent_external_owner_never_enable_hdr() {
        for external in [false, true] {
            let mut baseline = Baseline {
                native_sdr: true,
                present_seen: true,
                ..Baseline::default()
            };
            let epoch = baseline.begin(1, Instant::now()).unwrap();
            if external {
                baseline.observe_external(12);
            }
            assert!(!baseline.finish(epoch, external));
            assert!(!baseline.ready());
            assert_eq!(baseline.begin(2, Instant::now()), None);
        }
    }

    #[test]
    fn observed_sdr_still_waits_for_present_and_pq_is_not_an_sdr_baseline() {
        let mut baseline = Baseline::default();
        baseline.observe_external(12);
        baseline.present_seen = true;
        assert!(!baseline.ready());
        baseline.observe_external(0);
        assert!(baseline.ready());
        let mut unseen = Baseline::default();
        unseen.observe_external(0);
        assert!(!unseen.ready());
    }

    #[test]
    fn recovery_attempts_are_bounded_and_rate_limited() {
        let mut recovery = Recovery {
            object: 0,
            attempts: 0,
            next_attempt: None,
        };
        let now = Instant::now();
        for attempt in 0..3 {
            let time = now + OUTPUT_ENVIRONMENT_POLL_INTERVAL * attempt;
            assert!(recovery.begin(1, time));
            assert!(!recovery.begin(1, time));
        }
        assert!(!recovery.begin(1, now + Duration::from_secs(30)));
        assert!(recovery.begin(2, now + Duration::from_secs(30)));
    }

    #[test]
    fn late_description_rejects_wrong_format_foreign_window_and_nonflip() {
        let mut desc = SwapChainDesc {
            buffer_desc: ModeDesc {
                width: 1280,
                height: 720,
                format: 24,
                ..ModeDesc::default()
            },
            buffer_count: 3,
            swap_effect: 4,
            ..SwapChainDesc::default()
        };
        assert!(valid_description(&desc, true));
        assert!(!valid_description(&desc, false));
        desc.buffer_desc.format = 28;
        assert!(!valid_description(&desc, true));
        desc.buffer_desc.format = 24;
        desc.swap_effect = 0;
        assert!(!valid_description(&desc, true));
    }

    #[test]
    fn invalid_com_addresses_are_rejected_before_dereferencing() {
        assert!(unsafe { validate_vtable(ptr::null_mut(), 3) }.is_err());
        assert!(unsafe { validate_vtable(ptr::dangling_mut::<c_void>(), 3) }.is_err());
        let mut table = [ptr::null_mut(); 3];
        let mut object = table.as_mut_ptr();
        assert!(
            unsafe { validate_vtable((&mut object as *mut *mut *mut c_void).cast(), 3) }.is_err()
        );
    }
}

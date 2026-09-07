use std::{
    ffi::{OsString, c_void},
    mem,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

pub type Module = *mut c_void;
pub type Handle = *mut c_void;
pub type ThreadStart = unsafe extern "system" fn(*mut c_void) -> u32;

const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE: u32 = 0x10;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_WRITECOPY: u32 = 0x08;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;
const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;
const QDC_ONLY_ACTIVE_PATHS: u32 = 0x0000_0002;
const ERROR_SUCCESS: i32 = 0;
const ERROR_NOT_SUPPORTED: i32 = 50;
const ERROR_INVALID_PARAMETER: i32 = 87;
const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
const DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME: u32 = 1;
const DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO: u32 = 9;
const DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2: u32 = 15;
const DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR: u32 = 2;
const MAX_DISPLAY_PATHS: u32 = 128;
const MAX_DISPLAY_MODES: u32 = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdvancedColorState {
    pub query_version: u8,
    pub flags: u32,
    pub color_encoding: u32,
    pub bits_per_color_channel: u32,
    pub active_color_mode: Option<u32>,
    pub hdr_active: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Luid {
    low_part: u32,
    high_part: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigRational {
    numerator: u32,
    denominator: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfig2dRegion {
    cx: u32,
    cy: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct PointL {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct RectL {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigVideoSignalInfo {
    pixel_rate: u64,
    h_sync_freq: DisplayConfigRational,
    v_sync_freq: DisplayConfigRational,
    active_size: DisplayConfig2dRegion,
    total_size: DisplayConfig2dRegion,
    additional_signal_info: u32,
    scan_line_ordering: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigTargetMode {
    target_video_signal_info: DisplayConfigVideoSignalInfo,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigSourceMode {
    width: u32,
    height: u32,
    pixel_format: u32,
    position: PointL,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigDesktopImageInfo {
    path_source_size: PointL,
    desktop_image_region: RectL,
    desktop_image_clip: RectL,
}

#[repr(C)]
#[derive(Clone, Copy)]
union DisplayConfigModeUnion {
    target_mode: DisplayConfigTargetMode,
    source_mode: DisplayConfigSourceMode,
    desktop_image_info: DisplayConfigDesktopImageInfo,
}

impl Default for DisplayConfigModeUnion {
    fn default() -> Self {
        Self {
            target_mode: DisplayConfigTargetMode::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct DisplayConfigModeInfo {
    info_type: u32,
    id: u32,
    adapter_id: Luid,
    mode: DisplayConfigModeUnion,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigPathSourceInfo {
    adapter_id: Luid,
    id: u32,
    mode_info_idx: u32,
    status_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigPathTargetInfo {
    adapter_id: Luid,
    id: u32,
    mode_info_idx: u32,
    output_technology: u32,
    rotation: u32,
    scaling: u32,
    refresh_rate: DisplayConfigRational,
    scan_line_ordering: u32,
    target_available: i32,
    status_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigPathInfo {
    source_info: DisplayConfigPathSourceInfo,
    target_info: DisplayConfigPathTargetInfo,
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigDeviceInfoHeader {
    kind: u32,
    size: u32,
    adapter_id: Luid,
    id: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigSourceDeviceName {
    header: DisplayConfigDeviceInfoHeader,
    view_gdi_device_name: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigAdvancedColorInfo {
    header: DisplayConfigDeviceInfoHeader,
    flags: u32,
    color_encoding: u32,
    bits_per_color_channel: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct DisplayConfigAdvancedColorInfo2 {
    header: DisplayConfigDeviceInfoHeader,
    flags: u32,
    color_encoding: u32,
    bits_per_color_channel: u32,
    active_color_mode: u32,
}

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CloseHandle(object: Handle) -> i32;
    fn CreateThread(
        thread_attributes: *const c_void,
        stack_size: usize,
        start_address: Option<ThreadStart>,
        parameter: *mut c_void,
        creation_flags: u32,
        thread_id: *mut u32,
    ) -> Handle;
    fn DisableThreadLibraryCalls(module: Module) -> i32;
    fn FlushInstructionCache(process: Handle, base_address: *const c_void, size: usize) -> i32;
    fn GetCurrentProcess() -> Handle;
    fn GetCurrentProcessId() -> u32;
    fn GetModuleFileNameW(module: Module, filename: *mut u16, size: u32) -> u32;
    fn GetModuleHandleExW(
        flags: u32,
        module_name_or_address: *const u16,
        module: *mut Module,
    ) -> i32;
    fn GetModuleHandleW(module_name: *const u16) -> Module;
    fn Sleep(milliseconds: u32);
    fn VirtualAlloc(
        address: *mut c_void,
        size: usize,
        allocation_type: u32,
        protect: u32,
    ) -> *mut c_void;
    fn VirtualProtect(
        address: *mut c_void,
        size: usize,
        new_protect: u32,
        old_protect: *mut u32,
    ) -> i32;
    fn VirtualQuery(
        address: *const c_void,
        information: *mut MemoryBasicInformation,
        length: usize,
    ) -> usize;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowThreadProcessId(window: *mut c_void, process_id: *mut u32) -> u32;
    fn GetDisplayConfigBufferSizes(
        flags: u32,
        number_of_paths: *mut u32,
        number_of_modes: *mut u32,
    ) -> i32;
    fn QueryDisplayConfig(
        flags: u32,
        number_of_paths: *mut u32,
        paths: *mut DisplayConfigPathInfo,
        number_of_modes: *mut u32,
        modes: *mut DisplayConfigModeInfo,
        current_topology_id: *mut u32,
    ) -> i32;
    fn DisplayConfigGetDeviceInfo(request: *mut DisplayConfigDeviceInfoHeader) -> i32;
}

pub fn window_belongs_to_current_process(window: *mut c_void) -> bool {
    let mut process_id = 0;
    // HWND is an opaque handle validated by user32, not a dereferenced pointer.
    !window.is_null()
        && unsafe { GetWindowThreadProcessId(window, &mut process_id) } != 0
        && process_id == unsafe { GetCurrentProcessId() }
}

pub fn query_display_advanced_color(
    gdi_device_name: &[u16; 32],
) -> Result<AdvancedColorState, String> {
    if wide_name_units(gdi_device_name).is_empty() {
        return Err("DXGI output has an empty GDI device name".to_owned());
    }

    let paths = active_display_paths()?;
    let mut matching_state: Option<AdvancedColorState> = None;
    let mut matching_paths = 0usize;
    let mut source_name_failures = 0usize;

    for path in paths {
        let mut source_name = DisplayConfigSourceDeviceName {
            header: DisplayConfigDeviceInfoHeader {
                kind: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: mem::size_of::<DisplayConfigSourceDeviceName>() as u32,
                adapter_id: path.source_info.adapter_id,
                id: path.source_info.id,
            },
            ..DisplayConfigSourceDeviceName::default()
        };
        // The packet begins with the documented header and remains live and
        // writable for the duration of this synchronous User32 call.
        let source_request = (&mut source_name as *mut DisplayConfigSourceDeviceName)
            .cast::<DisplayConfigDeviceInfoHeader>();
        let source_result = unsafe { DisplayConfigGetDeviceInfo(source_request) };
        if source_result != ERROR_SUCCESS {
            source_name_failures += 1;
            continue;
        }
        if !wide_device_names_equal(&source_name.view_gdi_device_name, gdi_device_name) {
            continue;
        }

        matching_paths += 1;
        let state = query_target_advanced_color(path.target_info.adapter_id, path.target_info.id)?;
        if let Some(previous) = matching_state
            && previous != state
        {
            return Err(format!(
                "GDI output {} maps to multiple active DisplayConfig targets with different Advanced Color states",
                wide_name_text(gdi_device_name),
            ));
        }
        matching_state = Some(state);
    }

    matching_state.ok_or_else(|| {
        format!(
            "no active DisplayConfig target matched GDI output {} (matching paths={matching_paths}, source-name query failures={source_name_failures})",
            wide_name_text(gdi_device_name),
        )
    })
}

fn active_display_paths() -> Result<Vec<DisplayConfigPathInfo>, String> {
    for _ in 0..4 {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        // These pointers refer to initialized scalar storage and User32 only
        // writes the two documented element counts.
        let size_result = unsafe {
            GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
        };
        if size_result != ERROR_SUCCESS {
            return Err(format!(
                "GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS) failed with Win32 error {size_result}"
            ));
        }
        if path_count == 0
            || path_count > MAX_DISPLAY_PATHS
            || mode_count == 0
            || mode_count > MAX_DISPLAY_MODES
        {
            return Err(format!(
                "DisplayConfig returned implausible buffer counts: paths={path_count}, modes={mode_count}"
            ));
        }

        let mut paths = vec![DisplayConfigPathInfo::default(); path_count as usize];
        let mut modes = vec![DisplayConfigModeInfo::default(); mode_count as usize];
        let mut returned_path_count = path_count;
        let mut returned_mode_count = mode_count;
        // Both vectors use exact repr(C) layouts verified against wingdi.h,
        // and remain allocated while User32 fills at most the supplied counts.
        let query_result = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut returned_path_count,
                paths.as_mut_ptr(),
                &mut returned_mode_count,
                modes.as_mut_ptr(),
                ptr::null_mut(),
            )
        };
        if query_result == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if query_result != ERROR_SUCCESS {
            return Err(format!(
                "QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS) failed with Win32 error {query_result}"
            ));
        }
        if returned_path_count > path_count || returned_mode_count > mode_count {
            return Err("QueryDisplayConfig returned more entries than allocated".to_owned());
        }
        paths.truncate(returned_path_count as usize);
        return Ok(paths);
    }

    Err(
        "display topology changed repeatedly while QueryDisplayConfig was taking a snapshot"
            .to_owned(),
    )
}

fn query_target_advanced_color(
    adapter_id: Luid,
    target_id: u32,
) -> Result<AdvancedColorState, String> {
    let mut info2 = DisplayConfigAdvancedColorInfo2 {
        header: DisplayConfigDeviceInfoHeader {
            kind: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2,
            size: mem::size_of::<DisplayConfigAdvancedColorInfo2>() as u32,
            adapter_id,
            id: target_id,
        },
        ..DisplayConfigAdvancedColorInfo2::default()
    };
    // The packet is an exact repr(C) mirror of the Windows 11 structure and
    // begins with the header expected by DisplayConfigGetDeviceInfo.
    let info2_request = (&mut info2 as *mut DisplayConfigAdvancedColorInfo2)
        .cast::<DisplayConfigDeviceInfoHeader>();
    let info2_result = unsafe { DisplayConfigGetDeviceInfo(info2_request) };
    if info2_result == ERROR_SUCCESS {
        return Ok(advanced_color_state_from_v2(&info2));
    }
    if !matches!(info2_result, ERROR_INVALID_PARAMETER | ERROR_NOT_SUPPORTED) {
        return Err(format!(
            "DisplayConfigGetDeviceInfo(ADVANCED_COLOR_INFO_2) failed with Win32 error {info2_result}"
        ));
    }

    let mut info = DisplayConfigAdvancedColorInfo {
        header: DisplayConfigDeviceInfoHeader {
            kind: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
            size: mem::size_of::<DisplayConfigAdvancedColorInfo>() as u32,
            adapter_id,
            id: target_id,
        },
        ..DisplayConfigAdvancedColorInfo::default()
    };
    // Older supported Windows releases accept the v1 packet with the same
    // stable header and synchronously fill the trailing scalar fields.
    let info_request =
        (&mut info as *mut DisplayConfigAdvancedColorInfo).cast::<DisplayConfigDeviceInfoHeader>();
    let info_result = unsafe { DisplayConfigGetDeviceInfo(info_request) };
    if info_result != ERROR_SUCCESS {
        return Err(format!(
            "DisplayConfigGetDeviceInfo(ADVANCED_COLOR_INFO_2) failed with Win32 error {info2_result}; v1 fallback failed with Win32 error {info_result}"
        ));
    }
    Ok(advanced_color_state_from_v1(&info))
}

fn advanced_color_state_from_v2(info: &DisplayConfigAdvancedColorInfo2) -> AdvancedColorState {
    let advanced_color_active = info.flags & (1 << 1) != 0;
    let hdr_supported = info.flags & (1 << 4) != 0;
    AdvancedColorState {
        query_version: 2,
        flags: info.flags,
        color_encoding: info.color_encoding,
        bits_per_color_channel: info.bits_per_color_channel,
        active_color_mode: Some(info.active_color_mode),
        hdr_active: advanced_color_active
            && hdr_supported
            && info.active_color_mode == DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR,
    }
}

fn advanced_color_state_from_v1(info: &DisplayConfigAdvancedColorInfo) -> AdvancedColorState {
    let advanced_color_supported = info.flags & 1 != 0;
    let advanced_color_enabled = info.flags & (1 << 1) != 0;
    let wide_color_enforced = info.flags & (1 << 2) != 0;
    let advanced_color_force_disabled = info.flags & (1 << 3) != 0;
    AdvancedColorState {
        query_version: 1,
        flags: info.flags,
        color_encoding: info.color_encoding,
        bits_per_color_channel: info.bits_per_color_channel,
        active_color_mode: None,
        // The v1 packet uses one enable bit for the Advanced Color umbrella.
        // Windows 11 can also use it for SDR/WCG auto color management, which
        // sets wideColorEnforced. Reject that state so the fallback never
        // labels WCG composition as HDR.
        hdr_active: advanced_color_supported
            && advanced_color_enabled
            && !wide_color_enforced
            && !advanced_color_force_disabled,
    }
}

fn wide_device_names_equal(left: &[u16; 32], right: &[u16; 32]) -> bool {
    wide_name_text(left).eq_ignore_ascii_case(&wide_name_text(right))
}

fn wide_name_units(value: &[u16; 32]) -> &[u16] {
    let length = value
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(value.len());
    &value[..length]
}

fn wide_name_text(value: &[u16; 32]) -> String {
    String::from_utf16_lossy(wide_name_units(value))
}

pub unsafe fn disable_thread_notifications(module: Module) {
    let _ = unsafe { DisableThreadLibraryCalls(module) };
}

pub unsafe fn spawn_thread(start: ThreadStart) -> bool {
    let handle = unsafe {
        CreateThread(
            ptr::null(),
            0,
            Some(start),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        )
    };
    if handle.is_null() {
        return false;
    }

    let _ = unsafe { CloseHandle(handle) };
    true
}

pub fn sleep(milliseconds: u32) {
    unsafe { Sleep(milliseconds) };
}

pub unsafe fn main_module() -> Result<Module, String> {
    let module = unsafe { GetModuleHandleW(ptr::null()) };
    if module.is_null() {
        Err("GetModuleHandleW(NULL) failed".to_owned())
    } else {
        Ok(module)
    }
}

pub unsafe fn address_is_in_module(address: *const c_void, module_name: &str) -> bool {
    if address.is_null() {
        return false;
    }

    let wide_name = module_name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let expected = unsafe { GetModuleHandleW(wide_name.as_ptr()) };
    if expected.is_null() {
        return false;
    }

    let mut actual = ptr::null_mut();
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    unsafe {
        GetModuleHandleExW(flags, address.cast::<u16>(), &mut actual) != 0 && actual == expected
    }
}

pub unsafe fn address_is_executable(address: *const c_void) -> bool {
    if address.is_null() {
        return false;
    }

    let mut information = MemoryBasicInformation {
        base_address: ptr::null_mut(),
        allocation_base: ptr::null_mut(),
        allocation_protect: 0,
        partition_id: 0,
        region_size: 0,
        state: 0,
        protect: 0,
        kind: 0,
    };
    let queried = unsafe {
        VirtualQuery(
            address,
            &mut information,
            std::mem::size_of::<MemoryBasicInformation>(),
        )
    };
    queried == std::mem::size_of::<MemoryBasicInformation>()
        && information.state == MEM_COMMIT
        && information.protect & (PAGE_NOACCESS | PAGE_GUARD) == 0
        && information.protect
            & (PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
            != 0
}

pub unsafe fn range_is_readable(address: *const c_void, size: usize) -> bool {
    if address.is_null() || size == 0 {
        return false;
    }

    let start = address as usize;
    let Some(end) = start.checked_add(size) else {
        return false;
    };
    let mut current = start;
    while current < end {
        let mut information = MemoryBasicInformation {
            base_address: ptr::null_mut(),
            allocation_base: ptr::null_mut(),
            allocation_protect: 0,
            partition_id: 0,
            region_size: 0,
            state: 0,
            protect: 0,
            kind: 0,
        };
        let queried = unsafe {
            VirtualQuery(
                current as *const c_void,
                &mut information,
                std::mem::size_of::<MemoryBasicInformation>(),
            )
        };
        if queried != std::mem::size_of::<MemoryBasicInformation>()
            || information.state != MEM_COMMIT
            || information.protect & (PAGE_NOACCESS | PAGE_GUARD) != 0
            || information.protect
                & (PAGE_READONLY
                    | PAGE_READWRITE
                    | PAGE_WRITECOPY
                    | PAGE_EXECUTE_READ
                    | PAGE_EXECUTE_READWRITE
                    | PAGE_EXECUTE_WRITECOPY)
                == 0
        {
            return false;
        }

        let region_start = information.base_address as usize;
        let Some(region_end) = region_start.checked_add(information.region_size) else {
            return false;
        };
        if region_end <= current {
            return false;
        }
        current = region_end.min(end);
    }
    true
}

pub unsafe fn module_path(module: Module) -> Result<PathBuf, String> {
    let mut capacity = 512usize;

    loop {
        let mut buffer = vec![0u16; capacity];
        let length = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), capacity as u32) };
        if length == 0 {
            return Err("GetModuleFileNameW failed".to_owned());
        }
        if (length as usize) < capacity - 1 {
            buffer.truncate(length as usize);
            return Ok(PathBuf::from(OsString::from_wide(&buffer)));
        }

        capacity *= 2;
        if capacity > 32_768 {
            return Err("module path exceeds the Windows path limit".to_owned());
        }
    }
}

pub unsafe fn write_memory(address: *mut u8, bytes: &[u8]) -> Result<(), String> {
    if address.is_null() || bytes.is_empty() {
        return Err("invalid memory patch range".to_owned());
    }

    let mut old_protect = 0u32;
    if unsafe {
        VirtualProtect(
            address.cast(),
            bytes.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old_protect,
        )
    } == 0
    {
        return Err("VirtualProtect(PAGE_EXECUTE_READWRITE) failed".to_owned());
    }

    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), address, bytes.len()) };
    let process = unsafe { GetCurrentProcess() };
    let flush_ok = unsafe { FlushInstructionCache(process, address.cast(), bytes.len()) } != 0;

    let mut ignored = 0u32;
    let restore_ok =
        unsafe { VirtualProtect(address.cast(), bytes.len(), old_protect, &mut ignored) } != 0;

    if !flush_ok {
        return Err("FlushInstructionCache failed after applying the patch".to_owned());
    }
    if !restore_ok {
        return Err("VirtualProtect failed to restore page protection".to_owned());
    }

    Ok(())
}

pub unsafe fn write_pointer(address: *mut *mut c_void, value: *mut c_void) -> Result<(), String> {
    unsafe { write_memory(address.cast(), &usize::to_ne_bytes(value as usize)) }
}

pub unsafe fn clone_memory_region_containing(
    address: *const c_void,
    required_bytes_before_address: usize,
    required_bytes_after_address: usize,
    maximum_region_size: usize,
) -> Result<(*mut u8, *mut c_void, usize), String> {
    if address.is_null() {
        return Err("cannot clone memory around a null address".to_owned());
    }

    let mut information = MemoryBasicInformation {
        base_address: ptr::null_mut(),
        allocation_base: ptr::null_mut(),
        allocation_protect: 0,
        partition_id: 0,
        region_size: 0,
        state: 0,
        protect: 0,
        kind: 0,
    };
    let queried = unsafe {
        VirtualQuery(
            address,
            &mut information,
            std::mem::size_of::<MemoryBasicInformation>(),
        )
    };
    if queried != std::mem::size_of::<MemoryBasicInformation>() {
        return Err("VirtualQuery failed for the COM vtable".to_owned());
    }
    if information.state != MEM_COMMIT
        || information.protect & (PAGE_NOACCESS | PAGE_GUARD) != 0
        || information.region_size == 0
    {
        return Err("COM vtable is not in a readable committed region".to_owned());
    }
    let base = information.base_address as usize;
    let source = address as usize;
    let offset = source
        .checked_sub(base)
        .ok_or_else(|| "COM vtable is outside its queried memory region".to_owned())?;
    let required_end = offset
        .checked_add(required_bytes_after_address)
        .ok_or_else(|| "COM vtable clone size overflow".to_owned())?;
    if required_end > information.region_size {
        return Err("COM vtable extends beyond its readable memory region".to_owned());
    }

    // Some DXGI implementations place their COM vtable at the first byte of a
    // committed region, while others leave space for a negative metadata slot.
    // Preserve an existing prefix when present and synthesize zero-filled space
    // when it is absent so the shadow vtable works with both layouts.
    let prefix_padding = required_bytes_before_address.saturating_sub(offset);
    let clone_size = information
        .region_size
        .checked_add(prefix_padding)
        .ok_or_else(|| "COM vtable clone size overflow".to_owned())?;
    if clone_size > maximum_region_size {
        return Err(format!(
            "COM vtable memory clone is unexpectedly large ({clone_size} bytes)"
        ));
    }

    let clone = unsafe { allocate_read_write(clone_size) }?;
    unsafe {
        ptr::write_bytes(clone, 0, prefix_padding);
        ptr::copy_nonoverlapping(
            information.base_address.cast::<u8>(),
            clone.add(prefix_padding),
            information.region_size,
        )
    };
    let cloned_address = unsafe { clone.add(prefix_padding + offset) }.cast::<c_void>();
    Ok((clone, cloned_address, clone_size))
}

pub unsafe fn allocate_read_write(size: usize) -> Result<*mut u8, String> {
    if size == 0 {
        return Err("cannot allocate an empty memory region".to_owned());
    }
    let allocation = unsafe {
        VirtualAlloc(
            ptr::null_mut(),
            size,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    }
    .cast::<u8>();
    if allocation.is_null() {
        Err("VirtualAlloc(PAGE_READWRITE) failed".to_owned())
    } else {
        Ok(allocation)
    }
}

pub unsafe fn protect_read_only(address: *mut u8, size: usize) -> Result<(), String> {
    if address.is_null() || size == 0 {
        return Err("invalid read-only memory range".to_owned());
    }
    let mut old_protect = 0u32;
    if unsafe { VirtualProtect(address.cast(), size, PAGE_READONLY, &mut old_protect) } == 0 {
        Err("VirtualProtect(PAGE_READONLY) failed".to_owned())
    } else {
        Ok(())
    }
}

pub unsafe fn protect_read_write(address: *mut u8, size: usize) -> Result<(), String> {
    if address.is_null() || size == 0 {
        return Err("invalid read-write memory range".to_owned());
    }
    let mut old_protect = 0u32;
    if unsafe { VirtualProtect(address.cast(), size, PAGE_READWRITE, &mut old_protect) } == 0 {
        Err("VirtualProtect(PAGE_READWRITE) failed".to_owned())
    } else {
        Ok(())
    }
}

pub unsafe fn protect_execute_read(address: *mut u8, size: usize) -> Result<(), String> {
    if address.is_null() || size == 0 {
        return Err("invalid executable memory range".to_owned());
    }
    let mut old_protect = 0u32;
    if unsafe { VirtualProtect(address.cast(), size, PAGE_EXECUTE_READ, &mut old_protect) } == 0 {
        return Err("VirtualProtect(PAGE_EXECUTE_READ) failed".to_owned());
    }
    let process = unsafe { GetCurrentProcess() };
    if unsafe { FlushInstructionCache(process, address.cast(), size) } == 0 {
        return Err("FlushInstructionCache failed for executable memory".to_owned());
    }
    Ok(())
}

pub unsafe fn compare_exchange_pointer(
    address: *mut *mut c_void,
    expected: *mut c_void,
    replacement: *mut c_void,
) -> Result<bool, String> {
    if address.is_null() || !address.is_aligned() {
        return Err("invalid atomic pointer slot".to_owned());
    }
    let atomic = unsafe { AtomicPtr::from_ptr(address) };
    Ok(atomic
        .compare_exchange(expected, replacement, Ordering::AcqRel, Ordering::Acquire)
        .is_ok())
}

#[cfg(test)]
mod display_config_tests {
    use super::*;

    #[test]
    fn display_config_ffi_layouts_match_windows_sdk() {
        assert_eq!(mem::size_of::<Luid>(), 8);
        assert_eq!(mem::size_of::<DisplayConfigVideoSignalInfo>(), 48);
        assert_eq!(mem::size_of::<DisplayConfigModeInfo>(), 64);
        assert_eq!(mem::size_of::<DisplayConfigPathSourceInfo>(), 20);
        assert_eq!(mem::size_of::<DisplayConfigPathTargetInfo>(), 48);
        assert_eq!(mem::size_of::<DisplayConfigPathInfo>(), 72);
        assert_eq!(mem::size_of::<DisplayConfigDeviceInfoHeader>(), 20);
        assert_eq!(mem::size_of::<DisplayConfigSourceDeviceName>(), 84);
        assert_eq!(mem::size_of::<DisplayConfigAdvancedColorInfo>(), 32);
        assert_eq!(mem::size_of::<DisplayConfigAdvancedColorInfo2>(), 36);
    }

    #[test]
    fn advanced_color_v2_requires_active_hdr_mode() {
        let mut info = DisplayConfigAdvancedColorInfo2 {
            flags: (1 << 1) | (1 << 4) | (1 << 5),
            active_color_mode: DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR,
            bits_per_color_channel: 10,
            ..DisplayConfigAdvancedColorInfo2::default()
        };
        assert!(advanced_color_state_from_v2(&info).hdr_active);

        info.active_color_mode = 0;
        assert!(!advanced_color_state_from_v2(&info).hdr_active);
        info.active_color_mode = DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR;
        info.flags &= !(1 << 1);
        assert!(!advanced_color_state_from_v2(&info).hdr_active);
    }

    #[test]
    fn advanced_color_v1_rejects_disabled_wcg_or_force_disabled_state() {
        let mut info = DisplayConfigAdvancedColorInfo {
            flags: 1 | (1 << 1),
            bits_per_color_channel: 8,
            ..DisplayConfigAdvancedColorInfo::default()
        };
        assert!(advanced_color_state_from_v1(&info).hdr_active);

        info.flags |= 1 << 3;
        assert!(!advanced_color_state_from_v1(&info).hdr_active);
        info.flags = 1 | (1 << 1) | (1 << 2);
        assert!(!advanced_color_state_from_v1(&info).hdr_active);
        info.flags = 1;
        assert!(!advanced_color_state_from_v1(&info).hdr_active);
    }

    #[test]
    fn gdi_device_name_comparison_is_case_insensitive_and_null_terminated() {
        let mut upper = [0u16; 32];
        let mut lower = [0u16; 32];
        for (destination, source) in upper.iter_mut().zip(r"\\.\DISPLAY2".encode_utf16()) {
            *destination = source;
        }
        for (destination, source) in lower.iter_mut().zip(r"\\.\display2".encode_utf16()) {
            *destination = source;
        }
        assert!(wide_device_names_equal(&upper, &lower));
    }

    #[test]
    #[ignore = "requires an interactive Windows desktop with an active display"]
    fn live_display_config_probe_for_maintainers() {
        let mut states = Vec::new();
        for index in 1..=16 {
            let text = format!(r"\\.\DISPLAY{index}");
            let mut device_name = [0u16; 32];
            for (destination, source) in device_name.iter_mut().zip(text.encode_utf16()) {
                *destination = source;
            }
            if let Ok(state) = query_display_advanced_color(&device_name) {
                states.push((text, state));
            }
        }
        for (device, state) in &states {
            eprintln!("{device}: {state:?}");
        }

        for path in active_display_paths().expect("active DisplayConfig paths") {
            let mut source_name = DisplayConfigSourceDeviceName {
                header: DisplayConfigDeviceInfoHeader {
                    kind: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: mem::size_of::<DisplayConfigSourceDeviceName>() as u32,
                    adapter_id: path.source_info.adapter_id,
                    id: path.source_info.id,
                },
                ..DisplayConfigSourceDeviceName::default()
            };
            let source_result = unsafe {
                DisplayConfigGetDeviceInfo(
                    (&mut source_name as *mut DisplayConfigSourceDeviceName)
                        .cast::<DisplayConfigDeviceInfoHeader>(),
                )
            };
            if source_result != ERROR_SUCCESS {
                continue;
            }
            let mut info = DisplayConfigAdvancedColorInfo {
                header: DisplayConfigDeviceInfoHeader {
                    kind: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                    size: mem::size_of::<DisplayConfigAdvancedColorInfo>() as u32,
                    adapter_id: path.target_info.adapter_id,
                    id: path.target_info.id,
                },
                ..DisplayConfigAdvancedColorInfo::default()
            };
            let info_result = unsafe {
                DisplayConfigGetDeviceInfo(
                    (&mut info as *mut DisplayConfigAdvancedColorInfo)
                        .cast::<DisplayConfigDeviceInfoHeader>(),
                )
            };
            if info_result == ERROR_SUCCESS {
                eprintln!(
                    "{} v1 comparison: {:?}",
                    wide_name_text(&source_name.view_gdi_device_name),
                    advanced_color_state_from_v1(&info),
                );
            }
        }
        assert!(!states.is_empty(), "no active GDI display could be queried");
    }
}

//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
    /// CFunc | PE Export | ABI __cdecl | ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z
    #[link_name = "?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z"]
    pub fn I_ScSetServiceBitsA(p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: i32, p4: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z
    #[link_name = "?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z"]
    pub fn I_ScSetServiceBitsW(p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: i32, p4: *mut ::core::ffi::c_void) -> i32;

}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpGetLastBufferWithMarker(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x2414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpSetupRealTimeContext(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x2534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_TRACE_STREAM_CONTEXT@@QEAAPEAXI@Z
pub unsafe fn TRACE_STREAM_CONTEXT_scalar_deleting_destructor(this: *mut TRACE_STREAM_CONTEXT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TRACE_STREAM_CONTEXT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_Uninit@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAAXXZ
pub unsafe fn utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const_Uninit(this: *mut utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const) -> () {
    let address = crate::resolve(0x2fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ETWP_BUFFER_QUEUE@@QEAA@XZ
pub unsafe fn ETWP_BUFFER_QUEUE_ETWP_BUFFER_QUEUE() -> () {
    let address = crate::resolve(0x3504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@QEAA@XZ
pub unsafe fn utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const() -> () {
    let address = crate::resolve(0x3524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z
pub unsafe fn EtwpCleanupStreamList(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpFreeTraceContextWithLock(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x35dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_TRACELOG_CONTEXT@@QEAAPEAXI@Z
pub unsafe fn TRACELOG_CONTEXT_scalar_deleting_destructor(this: *mut TRACELOG_CONTEXT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x36a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TRACELOG_CONTEXT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_TRACELOG_CONTEXT@@QEAA@XZ
pub unsafe fn TRACELOG_CONTEXT_TRACELOG_CONTEXT(this: *mut TRACELOG_CONTEXT) -> () {
    let address = crate::resolve(0x36c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TRACELOG_CONTEXT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z
pub unsafe fn EtwpHeapPop(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z
pub unsafe fn EtwpHeapResortFromTop(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCalculateMaxStreams(p0: u32, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x3b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z
pub unsafe fn EtwpHeapCreate(p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z
pub unsafe fn EtwpDoEventCallbacks(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z
pub unsafe fn EtwpCleanupTraceLog(p0: *mut ::core::ffi::c_void, p1: u8) -> () {
    let address = crate::resolve(0x4854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpHeapPush(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_TRACE_STREAM_CONTEXT@@QEAA@XZ
pub unsafe fn TRACE_STREAM_CONTEXT_TRACE_STREAM_CONTEXT() -> () {
    let address = crate::resolve(0x4ed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpAdvanceToNewEventEx(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpGetNextBuffer(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpUpdateStreamQpcDelta(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpDoBufferCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpReadSpecialHeaderEvents@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@K@Z
pub unsafe fn EtwpReadSpecialHeaderEvents(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x5494);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z
pub unsafe fn EtwpProcessLogHeader(p0: *mut ::core::ffi::c_void, p1: u32, p2: u8) -> u32 {
    let address = crate::resolve(0x57fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u8) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpBuildEventTable(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x6200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z
pub unsafe fn EtwpGetNextEvent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x64e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpMapEventToEventTrace(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x66c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z
pub unsafe fn EtwpInsertBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCalculateCurrentTime(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x73a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z
pub unsafe fn EtwpCopyLogHeader(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x74e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpLookupNextBufferIndex(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x75ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpAddFileStream(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x7810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z
pub unsafe fn EtwpGetCurrentBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCacheMaxLogger@@YAXXZ
pub unsafe fn EtwpCacheMaxLogger() -> () {
    let address = crate::resolve(0x86a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpStartLogger(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x870c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z
pub unsafe fn EtwpCopyInfoToProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x880c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z
pub unsafe fn EtwpValidateLogFileMode(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x88c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z
pub unsafe fn EtwpCopyPropertiesToInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x89b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z
pub unsafe fn EtwpCheckFlagExtensions(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x8a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z
pub unsafe fn EtwpCopyFlagExtensions(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x8b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z
pub unsafe fn EtwpCheckForEnoughFreeSpace(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: u32) -> u32 {
    let address = crate::resolve(0x95f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpUpdateLogger(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x98b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpStopLogger(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x9934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpQueryAllTraces@@YAKPEAPEAU_EVENT_TRACE_PROPERTIES@@KPEAKK@Z
pub unsafe fn EtwpQueryAllTraces(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> u32 {
    let address = crate::resolve(0x9c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpFlushLogger(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xac48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpQueryLogger(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xaf44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z
pub unsafe fn EtwpFixupLoggerStrings(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xb21c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpIsPathExpandableW@@YAEPEBG@Z
pub unsafe fn EtwpIsPathExpandableW(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0xb2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpRegOpenKey@@YAJPEBGPEAPEAX@Z
pub unsafe fn EtwpRegOpenKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z
pub unsafe fn ScCreateDispatchTableW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xbf40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCheckServiceSids@@YAKXZ
pub unsafe fn ScCheckServiceSids() -> u32 {
    let address = crate::resolve(0xc0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z
pub unsafe fn ScProcessServiceHandleClose(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xcc40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScWaitForStart@@YAKXZ
pub unsafe fn ScWaitForStart() -> u32 {
    let address = crate::resolve(0xd440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientBindToLocalMachineUsingAlpc@@YAKPEAPEAX@Z
pub unsafe fn ScClientBindToLocalMachineUsingAlpc(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xd5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z
pub unsafe fn ScOpenServiceChannelHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0xd77c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScDispatcherLoop@@YAXPEAPEAX@Z
pub unsafe fn ScDispatcherLoop(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xd830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpMapEventToEventRecord(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x17170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAddBufferToStream@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpAddBufferToStream(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x18290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAdvanceToNextBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpAdvanceToNextBuffer(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x1a2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpDecompressBufferInPlace(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1a790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z
pub unsafe fn ScQueryServiceConfigEx(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z
pub unsafe fn EtwpUpdateBufferEntryQpcDelta(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z
pub unsafe fn EtwpIsQpcDeltaEvent(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x1b9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z
pub unsafe fn EtwpGetEventSequence(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x1d470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwGetExtendedSystemHeaderSize@@YAKK@Z
pub unsafe fn EtwGetExtendedSystemHeaderSize(p0: u32) -> u32 {
    let address = crate::resolve(0x1dd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpRemovePlaybackEngineBufferReference@@YAJPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpRemovePlaybackEngineBufferReference(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z
pub unsafe fn ScNotifyServiceStatusChangeLight(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1e1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpFreeRtBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpFreeRtBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ed04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z
pub unsafe fn ScGetDispatchEntry(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1eeac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0PredefinedIsolationManifests@@AEAA@XZ
pub unsafe fn PredefinedIsolationManifests_PredefinedIsolationManifests() -> () {
    let address = crate::resolve(0x1f7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x1fd24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z
pub unsafe fn EtwpValidateTraceProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x20608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z
pub unsafe fn ScAdjustSidState(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x21194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$unordered_map@PEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@U?$hash@PEBUETW_BUFFER_HEADER@@@utl@@U?$equal_to@PEBUETW_BUFFER_HEADER@@@4@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@4@@utl@@QEAA@XZ
pub unsafe fn utl_unordered_map_struct_ETW_BUFFER_HEADER_const____struct_PROCESS_TRACE_BUFFER_REF_ENTRY__struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_unordered_map_struct_ETW_BUFFER_HEADER_const____struct_PROCESS_TRACE_BUFFER_REF_ENTRY__struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY() -> () {
    let address = crate::resolve(0x21b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@IEAA@XZ
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0() -> () {
    let address = crate::resolve(0x21b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z
pub unsafe fn ScNotifyServiceStatusChange(p0: *mut ::core::ffi::c_void, p1: i32, p2: u32, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x22084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetClientProcessIdentifier@@YAKPEAUSC_HANDLE__@@PEAT_USERVICE_NOTIFY_CLIENT_IDENTIFIERS@@PEAH@Z
pub unsafe fn ScGetClientProcessIdentifier(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x225dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpFreeBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@K@Z
pub unsafe fn EtwpAllocateTraceHandle(p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x23188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_TRACELOG_CONTEXT@@QEAA@XZ
pub unsafe fn TRACELOG_CONTEXT_TRACELOG_CONTEXT_2() -> () {
    let address = crate::resolve(0x232cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z
pub unsafe fn EtwpCopyLogfileInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x23340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z
pub unsafe fn ScAdjustServiceMainThreadPriority(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x23774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpValidateFilterDescriptors(p0: u8, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x23890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u8, u32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCleanupRealTimeState@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCleanupRealTimeState(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x242fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScNotifyNdr@@YAKXZ
pub unsafe fn ScNotifyNdr() -> u32 {
    let address = crate::resolve(0x24eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z
pub unsafe fn ScNotifyServiceStatusChangeApc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x24f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z
pub unsafe fn EtwpSysConfigRundown(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x250a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z
pub unsafe fn ScReadServiceAliasFromRegistry(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x25490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$guid_to_string_upper@G@tlx@@YAXPEAGAEBU_GUID@@_N@Z
pub unsafe fn tlx_guid_to_string_upper_unsigned_short(this: *mut tlx, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x25854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut tlx, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsBufferFromBufferCacheSpace@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn IsBufferFromBufferCacheSpace(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x25d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z
pub unsafe fn ScCopyTriggerInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x25dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCalculateTimeMultipler(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z
pub unsafe fn ScSvcctrlThreadA(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x27b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z
pub unsafe fn ScSvcctrlThreadW(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x27b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z
pub unsafe fn ScCloseServiceChannelHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x27fa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpDecompressStreamBuffer(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x27ff4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z
pub unsafe fn EtwpDefaultEventCallback(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x28100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpQueryRealTimeTraceProperties@@YAKPEAGPEAU_REALTIME_TRACE_PROPERTIES@@PEAK2@Z
pub unsafe fn EtwpQueryRealTimeTraceProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x286a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDecompressBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEAEK1KPEAK@Z
pub unsafe fn EtwpDecompressBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x28854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpAdvanceToNewEvent(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x28930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_FreeBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_FreeBuckets(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0) -> () {
    let address = crate::resolve(0x290d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z
pub unsafe fn ScConvertToUnicode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x29854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpDoBufferCallback2@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpDoBufferCallback2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x29be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z
pub unsafe fn ETL_VER_LESS_THAN_1_3(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x29f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2a4b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2a4b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MemoryFree@@YAXPEAX@Z
pub unsafe fn MemoryFree(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2be04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2d9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenSCManagerLegacy@@YAKPEBG0KHPEAPEAX@Z
pub unsafe fn OpenSCManagerLegacy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x47c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCompareServiceTags@@YAHPEAXPEBX1@Z
pub unsafe fn ScCompareServiceTags(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z
pub unsafe fn ScCreateDispatchTableA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4a638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z
pub unsafe fn ScGetServiceTagsReferencingModule(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4a814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z
pub unsafe fn ScLowerThreadPriorityAndResume(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4a938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientBindToServerLegacy@@YAKPEAGPEAPEAX@Z
pub unsafe fn ScClientBindToServerLegacy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4add0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientBindToServerUsingNamedPipes@@YAKPEAGPEAPEAX@Z
pub unsafe fn ScClientBindToServerUsingNamedPipes(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4aed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z
pub unsafe fn ScClientBindToServerUsingTCP(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4af6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientCanonicalizeServerName@@YAKPEBGPEAPEAG@Z
pub unsafe fn ScClientCanonicalizeServerName(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4b160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientInitLegacyBindTlsSlot@@YAKXZ
pub unsafe fn ScClientInitLegacyBindTlsSlot() -> u32 {
    let address = crate::resolve(0x4b350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientMarkServerAsNeedingNamedPipeFallback@@YAXPEAXH@Z
pub unsafe fn ScClientMarkServerAsNeedingNamedPipeFallback(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x4b3d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScClientRetrieveTCPConnectTimeoutOnceCallback@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z
pub unsafe fn ScClientRetrieveTCPConnectTimeoutOnceCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4b530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScLookupServerName@@YAHPEBG@Z
pub unsafe fn ScLookupServerName(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z
pub unsafe fn ScAddCreatedDeletedServiceNames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x4b7f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z
pub unsafe fn ScAddRemoveCallbackPendingBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x4b968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScApcNotifyCallback@@YAXPEAX00@Z
pub unsafe fn ScApcNotifyCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ba60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z
pub unsafe fn ScCleanupNotifyList(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4bb0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z
pub unsafe fn ScCommonNotifyCallback(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4bbbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z
pub unsafe fn ScGetNotifyList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4bddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z
pub unsafe fn ScGetNotifyResults(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4c084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScGetNotifyThread@@YAKPEAX@Z
pub unsafe fn ScGetNotifyThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4c220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScInitializeNotify@@YAKXZ
pub unsafe fn ScInitializeNotify() -> u32 {
    let address = crate::resolve(0x4c340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScIsCallbackPending@@YAHPEAUSC_HANDLE__@@@Z
pub unsafe fn ScIsCallbackPending(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z
pub unsafe fn ScNotifyThreadCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4c56c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z
pub unsafe fn ScRundownNotifyList(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x4c758);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z
pub unsafe fn lambda_152aa9d2a3a0648fa2fa7fcef514b376_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ced0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z
pub unsafe fn lambda_1ad7ecfab602a777ecf020873216a663_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4cf00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_5035b992506f4af81a770c5842624510_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4cf30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_d51448ba32f8ef42e59400edd4566183_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4cfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z
pub unsafe fn lambda_fee8cea507d2413a58be13acfb66740a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$_FindFirst@U_FindFirstFind@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@PEBUETW_BUFFER_HEADER@@@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEBA?AU_FindFirstFind@01@AEBQEBUETW_BUFFER_HEADER@@@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_FindFirst_struct_utl___HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0____FindFirstFind__struct_ETW_BUFFER_HEADER_const(this: *const utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4d020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$_PushBackOne2@AEBQEBU_WMI_BUFFER_HEADER@@@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAA_NAEBQEBU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const_PushBackOne2_struct__WMI_BUFFER_HEADER_const___const(this: *mut utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl_vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFFER_HEADER_const, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$_TryEmplace@AEBQEBUETW_BUFFER_HEADER@@AEA_KH@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@IEAA?AU?$pair@V?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@utl@@_N@1@AEBQEBUETW_BUFFER_HEADER@@AEA_K$$QEAH@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_TryEmplace_struct_ETW_BUFFER_HEADER_const___const____uint64_t____int(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4d224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$find@X@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@1@AEBQEBUETW_BUFFER_HEADER@@@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_find_void(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4d46c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$string_to_guid@PEAG@tlx@@YAPEAGPEAU_GUID@@AEBQEAG@Z
pub unsafe fn tlx_string_to_guid_unsigned_short(this: *mut tlx, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4d4b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut tlx, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$_UninitializedAllocation@V?$allocator@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@@utl@@@utl@@QEAA@XZ
pub unsafe fn utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY(this: *mut utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY) -> () {
    let address = crate::resolve(0x4da64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCopyLogfileInfoFromOptions@@YAKPEAU_TRACELOG_CONTEXT@@PEBUETW_OPEN_TRACE_OPTIONS@@PEBG2@Z
pub unsafe fn EtwpCopyLogfileInfoFromOptions(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4e484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z
pub unsafe fn EtwpGetCallbackRoutine(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4e5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpIsXboxGameCore@@YAEXZ
pub unsafe fn EtwpIsXboxGameCore() -> u8 {
    let address = crate::resolve(0x4e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u8 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpProcessHeaderBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEBU_WMI_BUFFER_HEADER@@@Z
pub unsafe fn EtwpProcessHeaderBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4e750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?_FindInsertPos@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AU_InsertPosResult@12@AEBQEBUETW_BUFFER_HEADER@@@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_FindInsertPos(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x508ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_InitBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_InitBuckets(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0) -> () {
    let address = crate::resolve(0x50c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_InsertAt@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@AEBU_InsertPosResult@12@PEAU?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@2@@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_InsertAt(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x50c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?_Rehash@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA_NE@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_Rehash(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: u8) -> bool {
    let address = crate::resolve(0x50d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, u8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?erase@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@V?$_DlistConstIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@@Z
pub unsafe fn utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0_erase(this: *mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x51094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY___struct_utl__hash_struct_ETW_BUFFER_HEADER_const_____struct_utl__equal_to_struct_ETW_BUFFER_HEADER_const_____class_utl__allocator_struct_utl__pair_struct_ETW_BUFFER_HEADER_const___const__struct_PROCESS_TRACE_BUFFER_REF_ENTRY_____0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?hex_to_u4@tlx@@YAII@Z
pub unsafe fn tlx_hex_to_u4(this: *mut tlx, p0: u32) -> u32 {
    let address = crate::resolve(0x51130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut tlx, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpIsPathExpandableA@@YAEPEBD@Z
pub unsafe fn EtwpIsPathExpandableA(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x52f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_lock@Vmutex@utl@@@utl@@QEAA@XZ
pub unsafe fn utl_unique_lock_class_utl__mutex_unique_lock_class_utl__mutex(this: *mut utl_unique_lock_class_utl__mutex) -> () {
    let address = crate::resolve(0x53ed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl_unique_lock_class_utl__mutex) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAdvanceToNextBufferInBufferStream@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z
pub unsafe fn EtwpAdvanceToNextBufferInBufferStream(p0: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x53efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCleanupBufferStreamState@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCleanupBufferStreamState(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5405c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z
pub unsafe fn EtwpGenerateHeaderEventForRealtime(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x542a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGenerateLogHeaderForRealtime@@YAKPEAU_EVENT_TRACE_PROPERTIES@@KPEAU_TRACE_LOGFILE_HEADER@@@Z
pub unsafe fn EtwpGenerateLogHeaderForRealtime(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x54418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z
pub unsafe fn EtwpGetTimeZoneInformation(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x545d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpQueryMaximumProcessors@@YAKXZ
pub unsafe fn EtwpQueryMaximumProcessors() -> u32 {
    let address = crate::resolve(0x54a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpRealTimeDisconnect@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpRealTimeDisconnect(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Pop@ETWP_BUFFER_QUEUE@@QEAAPEBU_WMI_BUFFER_HEADER@@XZ
pub unsafe fn ETWP_BUFFER_QUEUE_Pop(this: *mut ETWP_BUFFER_QUEUE) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ETWP_BUFFER_QUEUE) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_0374aa0a5d1201b2358c6bce99369c58_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z
pub unsafe fn lambda_aa194dc0bf891154933407eb98fb868a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z
pub unsafe fn EtwpAddSystemExtendedItems(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGetFreeBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpGetFreeBuffer(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGuidToGroup@@YAEPEBU_GUID@@PEAE@Z
pub unsafe fn EtwpGuidToGroup(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u8 {
    let address = crate::resolve(0x54da4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u8 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpCleanupCompression(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x56ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpInitializeCompression(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x56b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z
pub unsafe fn EtwpIncrementLoggerFile(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x56bc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpRealtimeTransition@@YAKPEAU_WMI_LOGGER_INFORMATION@@@Z
pub unsafe fn EtwpRealtimeTransition(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x56c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpChangePrivs@@YAKEPEAK@Z
pub unsafe fn EtwpChangePrivs(p0: u8, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x56cac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u8, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z
pub unsafe fn EtwpGuidToString(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x56e04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z
pub unsafe fn EtwpSetOrAddAce(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: u8) -> u32 {
    let address = crate::resolve(0x56eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, u8) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z
pub unsafe fn EtwpSetWmiGuidSecurity(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x57134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z
pub unsafe fn EtwpBuildEventTableCompressedBufferingMode(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x574c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@D@?$SP@EV?$SP_MEM@E@@@@QEBAPEADXZ
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_GetPtrAs_char(this: *const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@E@?$SP@EV?$SP_HLOCAL@E@@@@QEBAPEAEXZ
pub unsafe fn SP_unsigned_char__class_SP_HLOCAL_unsigned_char_GetPtrAs_unsigned_char(this: *const SP_unsigned_char__class_SP_HLOCAL_unsigned_char) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_char__class_SP_HLOCAL_unsigned_char) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@E@?$SP@EV?$SP_MEM@E@@@@QEBAPEAEXZ
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_GetPtrAs_unsigned_char(this: *const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@G@?$SP@EV?$SP_MEM@E@@@@QEBAPEAGXZ
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_GetPtrAs_unsigned_short(this: *const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@K@?$SP@KV?$SP_MEM@K@@@@QEBAPEAKXZ
pub unsafe fn SP_unsigned_long__class_SP_MEM_unsigned_long_GetPtrAs_unsigned_long(this: *const SP_unsigned_long__class_SP_MEM_unsigned_long) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_long__class_SP_MEM_unsigned_long) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@PEAG@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEBAPEAPEAGXZ
pub unsafe fn SP_unsigned_short____class_SP_MEM_unsigned_short_GetPtrAs_unsigned_short(this: *const SP_unsigned_short____class_SP_MEM_unsigned_short) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_short____class_SP_MEM_unsigned_short) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$GetPtrAs@X@?$SP@EV?$SP_MEM@E@@@@QEBAPEAXXZ
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_GetPtrAs_void(this: *const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SP_unsigned_char__class_SP_MEM_unsigned_char) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$SP@EV?$SP_HLOCAL@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z
pub unsafe fn SP_unsigned_char__class_SP_HLOCAL_unsigned_char_operator(this: *mut SP_unsigned_char__class_SP_HLOCAL_unsigned_char, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_char__class_SP_HLOCAL_unsigned_char, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$SP@EV?$SP_MEM@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_operator(this: *mut SP_unsigned_char__class_SP_MEM_unsigned_char, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_char__class_SP_MEM_unsigned_char, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$SP@KV?$SP_MEM@K@@@@QEAAAEAV0@V?$CTypeWrapper@PEAK@@@Z
pub unsafe fn SP_unsigned_long__class_SP_MEM_unsigned_long_operator(this: *mut SP_unsigned_long__class_SP_MEM_unsigned_long, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_long__class_SP_MEM_unsigned_long, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAAEAV0@V?$CTypeWrapper@PEAPEAG@@@Z
pub unsafe fn SP_unsigned_short____class_SP_MEM_unsigned_short_operator(this: *mut SP_unsigned_short____class_SP_MEM_unsigned_short, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_short____class_SP_MEM_unsigned_short, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BitBlt@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@HHHH0HHK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_BitBlt(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32, p7: i32, p8: u32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32, i32, i32, i32, *mut ::core::ffi::c_void, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateCompatibleBitmap@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@HH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_CreateCompatibleBitmap(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateCompatibleDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAU2@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_CreateCompatibleDC(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDIBSection@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@PEBUtagBITMAPINFO@@IPEAPEAXPEAXK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_CreateDIBSection(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFontIndirectW@WARBIRD_DELAY_LOAD@@YAPEAUHFONT__@@PEBUtagLOGFONTW@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_CreateFontIndirectW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSolidBrush@WARBIRD_DELAY_LOAD@@YAPEAUHBRUSH__@@K@Z
pub unsafe fn WARBIRD_DELAY_LOAD_CreateSolidBrush(this: *mut WARBIRD_DELAY_LOAD, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteDC@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_DeleteDC(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteObject@WARBIRD_DELAY_LOAD@@YAHPEAX@Z
pub unsafe fn WARBIRD_DELAY_LOAD_DeleteObject(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumDisplaySettingsW@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAU_devicemodeW@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_EnumDisplaySettingsW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FillRect@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEBUtagRECT@@PEAUHBRUSH__@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_FillRect(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@I@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetCurrentObject(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetDC(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDCEx@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@PEAUHRGN__@@K@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetDCEx(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDIBits@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAUHBITMAP__@@IIPEAXPEAUtagBITMAPINFO@@I@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetDIBits(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: u32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesktopWindow@WARBIRD_DELAY_LOAD@@YAPEAUHWND__@@XZ
pub unsafe fn WARBIRD_DELAY_LOAD_GetDesktopWindow(this: *mut WARBIRD_DELAY_LOAD) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceCaps@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetDeviceCaps(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLocaleInfoEx@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAGH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetLocaleInfoEx(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetObjectW@WARBIRD_DELAY_LOAD@@YAHPEAXH0@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetObjectW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetProcessWindowStation@WARBIRD_DELAY_LOAD@@YAPEAUHWINSTA__@@XZ
pub unsafe fn WARBIRD_DELAY_LOAD_GetProcessWindowStation(this: *mut WARBIRD_DELAY_LOAD) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStockObject@WARBIRD_DELAY_LOAD@@YAPEAXH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetStockObject(this: *mut WARBIRD_DELAY_LOAD, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSysColor@WARBIRD_DELAY_LOAD@@YAKH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetSysColor(this: *mut WARBIRD_DELAY_LOAD, p0: i32) -> u32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSystemMetrics@WARBIRD_DELAY_LOAD@@YAHH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetSystemMetrics(this: *mut WARBIRD_DELAY_LOAD, p0: i32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetThreadDesktop@WARBIRD_DELAY_LOAD@@YAPEAUHDESK__@@K@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetThreadDesktop(this: *mut WARBIRD_DELAY_LOAD, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserObjectInformationW@WARBIRD_DELAY_LOAD@@YAHPEAXH0KPEAK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetUserObjectInformationW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserPreferredUILanguages@WARBIRD_DELAY_LOAD@@YAHKPEAKPEAG0@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetUserPreferredUILanguages(this: *mut WARBIRD_DELAY_LOAD, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?InvalidateRect@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@H@Z
pub unsafe fn WARBIRD_DELAY_LOAD_InvalidateRect(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LCIDToLocaleName@WARBIRD_DELAY_LOAD@@YAHKPEAGHK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_LCIDToLocaleName(this: *mut WARBIRD_DELAY_LOAD, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32, p3: u32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32, *mut ::core::ffi::c_void, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LocaleNameToLCID@WARBIRD_DELAY_LOAD@@YAKPEBGK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_LocaleNameToLCID(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MultiByteToWideChar@WARBIRD_DELAY_LOAD@@YAHIKPEBDHPEAGH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_MultiByteToWideChar(this: *mut WARBIRD_DELAY_LOAD, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void, p5: i32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDC@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUHDC__@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_ReleaseDC(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SelectObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@PEAX@Z
pub unsafe fn WARBIRD_DELAY_LOAD_SelectObject(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTextColor@WARBIRD_DELAY_LOAD@@YAKPEAUHDC__@@K@Z
pub unsafe fn WARBIRD_DELAY_LOAD_SetTextColor(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SleepEx@WARBIRD_DELAY_LOAD@@YAKKH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_SleepEx(this: *mut WARBIRD_DELAY_LOAD, p0: u32, p1: i32) -> u32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SystemParametersInfoW@WARBIRD_DELAY_LOAD@@YAHIIPEAXI@Z
pub unsafe fn WARBIRD_DELAY_LOAD_SystemParametersInfoW(this: *mut WARBIRD_DELAY_LOAD, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x5dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, u32, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DrawTextExW@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAGHPEAUtagRECT@@IPEAUtagDRAWTEXTPARAMS@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_DrawTextExW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?GdiGradientFill@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAU_TRIVERTEX@@KPEAXKK@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GdiGradientFill(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorInfoW@WARBIRD_DELAY_LOAD@@YAHPEAUHMONITOR__@@PEAUtagMONITORINFO@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_GetMonitorInfoW(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogicalToPhysicalPointForPerMonitorDPI@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUtagPOINT@@@Z
pub unsafe fn WARBIRD_DELAY_LOAD_LogicalToPhysicalPointForPerMonitorDPI(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MonitorFromWindow@WARBIRD_DELAY_LOAD@@YAPEAUHMONITOR__@@PEAUHWND__@@K@Z
pub unsafe fn WARBIRD_DELAY_LOAD_MonitorFromWindow(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OffsetRect@WARBIRD_DELAY_LOAD@@YAHPEAUtagRECT@@HH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_OffsetRect(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RedrawWindow@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@PEAUHRGN__@@I@Z
pub unsafe fn WARBIRD_DELAY_LOAD_RedrawWindow(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBkMode@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z
pub unsafe fn WARBIRD_DELAY_LOAD_SetBkMode(this: *mut WARBIRD_DELAY_LOAD, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x5dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MulDiv@WARBIRD_DELAY_LOAD@@YAHHHH@Z
pub unsafe fn WARBIRD_DELAY_LOAD_MulDiv(this: *mut WARBIRD_DELAY_LOAD, p0: i32, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x5dd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WARBIRD_DELAY_LOAD, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ
pub unsafe fn SH_void____class_SH_HANDLE_Reset(this: *mut SH_void____class_SH_HANDLE) -> () {
    let address = crate::resolve(0x5dd2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SH_void____class_SH_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ
pub unsafe fn SP_unsigned_char__class_SP_HLOCAL_unsigned_char_Reset(this: *mut SP_unsigned_char__class_SP_HLOCAL_unsigned_char) -> () {
    let address = crate::resolve(0x5dd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_char__class_SP_HLOCAL_unsigned_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ
pub unsafe fn SP_unsigned_char__class_SP_MEM_unsigned_char_Reset(this: *mut SP_unsigned_char__class_SP_MEM_unsigned_char) -> () {
    let address = crate::resolve(0x5dd94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_char__class_SP_MEM_unsigned_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ
pub unsafe fn SP_unsigned_short__class_SP_MEM_unsigned_short_Reset(this: *mut SP_unsigned_short__class_SP_MEM_unsigned_short) -> () {
    let address = crate::resolve(0x5dd94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_short__class_SP_MEM_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ
pub unsafe fn SP_unsigned_long__class_SP_MEM_unsigned_long_Reset(this: *mut SP_unsigned_long__class_SP_MEM_unsigned_long) -> () {
    let address = crate::resolve(0x5dd94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_long__class_SP_MEM_unsigned_long) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ
pub unsafe fn SP_unsigned_short____class_SP_MEM_unsigned_short_Reset(this: *mut SP_unsigned_short____class_SP_MEM_unsigned_short) -> () {
    let address = crate::resolve(0x5dd94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SP_unsigned_short____class_SP_MEM_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationManifest@@YAJPEBU_UNICODE_STRING@@PEAVIsolationConfig@@PEAH@Z
pub unsafe fn ParseIsolationManifest(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Activation__ComponentActivationResultPrivate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Activation__ComponentActivationResultPrivate) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Activation__ComponentActivationResultPrivate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIAsyncAction@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncAction_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncAction) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IAsyncAction) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IAsyncInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IAsyncInfo) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IAsyncInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__Private__IComponentStatics2_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Private__IComponentStatics2) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Private__IComponentStatics2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtendedExecutionForegroundSession_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtendedExecutionForegroundSession) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtendedExecutionForegroundSession) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IMarshal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IMarshal) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IMarshal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IUnknown_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IUnknown) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IUnknown) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIVectorStatics@Detail@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_InternalRelease(this: *mut Microsoft_WRL_ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 {
    let address = crate::resolve(0x5e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z
pub unsafe fn ParseIsolationConfigCapabilityElement(p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z
pub unsafe fn ParseIsolationConfigConsumesElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ed98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z
pub unsafe fn ParseIsolationConfigContainerElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z
pub unsafe fn ParseIsolationConfigContainerGroupElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fa48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z
pub unsafe fn ParseIsolationConfigIsolationElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6036c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z
pub unsafe fn ParseIsolationConfigMitigationsElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6076c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z
pub unsafe fn ParseIsolationConfigOptionElement(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0IsolationContainer@@QEAA@AEBV0@@Z
pub unsafe fn IsolationContainer_IsolationContainer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x614f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0IsolationContainer@@QEAA@XZ
pub unsafe fn IsolationContainer_IsolationContainer_2() -> () {
    let address = crate::resolve(0x61620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IsolationContainer@@QEAA@XZ
pub unsafe fn IsolationContainer_IsolationContainer_3(this: *mut IsolationContainer) -> () {
    let address = crate::resolve(0x61790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IsolationContainer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z
pub unsafe fn IsolationContainer_operator(this: *mut IsolationContainer, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x617cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IsolationContainer, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPackageCapabilitySid@IsolationContainer@@AEBA_NPEAPEAX@Z
pub unsafe fn IsolationContainer_GetPackageCapabilitySid(this: *const IsolationContainer, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x625f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const IsolationContainer, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0IsolationConfig@@QEAA@XZ
pub unsafe fn IsolationConfig_IsolationConfig() -> () {
    let address = crate::resolve(0x630e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IsolationConfig@@QEAA@XZ
pub unsafe fn IsolationConfig_IsolationConfig_2(this: *mut IsolationConfig) -> () {
    let address = crate::resolve(0x63114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IsolationConfig) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z
pub unsafe fn IsolationConfig_FreeSidArray(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x6313c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1MitigationOptions@@QEAA@XZ
pub unsafe fn MitigationOptions_MitigationOptions(this: *mut MitigationOptions) -> () {
    let address = crate::resolve(0x63e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut MitigationOptions) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0Capability@@QEAA@AEBV0@@Z
pub unsafe fn Capability_Capability(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x64cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1Capability@@QEAA@XZ
pub unsafe fn Capability_Capability_2(this: *mut Capability) -> () {
    let address = crate::resolve(0x64d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Capability) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAllAppPackagesSid@Capability@@QEBA_NXZ
pub unsafe fn Capability_IsAllAppPackagesSid(this: *const Capability) -> bool {
    let address = crate::resolve(0x64d48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const Capability) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$CreateExternalVector@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@detail@Internal@Collections@Foundation@Windows@@YAJP8IVectorStatics@Detail@234@EAAJPEAPEAU?$IVector@PEAUHSTRING__@@@234@@ZPEAPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@1234@@Z
pub unsafe fn Windows_Foundation_Collections_Internal_detail_CreateExternalVector_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING(this: *mut Windows_Foundation_Collections_Internal_detail, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x653e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Windows_Foundation_Collections_Internal_detail, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z
pub unsafe fn Microsoft_WRL_Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate__class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6551c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z
pub unsafe fn Microsoft_WRL_Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate__class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z
pub unsafe fn Microsoft_WRL_Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate__class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x657b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0FtmBase@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_FtmBase_FtmBase() -> () {
    let address = crate::resolve(0x65db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$MakeAllocator@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Details@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () {
    let address = crate::resolve(0x65e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer______struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationModel__Core__RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$MakeAllocator@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Details@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () {
    let address = crate::resolve(0x65e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult____struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$MakeAllocator@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Details@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate(this: *mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () {
    let address = crate::resolve(0x65e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_MakeAllocator_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsyncActionCompletedHandler__struct_Windows__Foundation__IAsyncAction__struct_Windows__Foundation__IAsyncAction____enum_tagCOWAIT_FLAGS__void_______2___FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAA@XZ
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_FTMEventDelegate(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () {
    let address = crate::resolve(0x65ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAA@XZ
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_FTMEventDelegate(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () {
    let address = crate::resolve(0x65f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAA@XZ
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_FTMEventDelegate(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () {
    let address = crate::resolve(0x65f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase_vector_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase_vector_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase_vector_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase_scalar_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase_scalar_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase_scalar_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x65fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_vector_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x66020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_scalar_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x66020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_class_Windows_ApplicationModel_Core_RestrictedAppContainer_____struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer______struct_Windows_Foundation_IAsyncOperation_class_Windows_ApplicationModel_Core_RestrictedAppContainer_______enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_vector_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x66060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_scalar_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x66060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncOperationCompletedHandler_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult___struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult____struct_Windows_Foundation_IAsyncOperation_enum_Windows_ApplicationModel_ExtendedExecution_Foreground_ExtendedExecutionForegroundResult_____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_vector_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x660a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@EEAAPEAXI@Z
pub unsafe fn long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate_scalar_deleting_destructor(this: *mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x660a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut long___cdecl_WaitForCompletion_struct_Windows_Foundation_IAsyncActionCompletedHandler__struct_Windows_Foundation_IAsyncAction__struct_Windows_Foundation_IAsyncAction____enum_tagCOWAIT_FLAGS__void______2__FTMEventDelegate, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z
pub unsafe fn Microsoft_WRL_Wrappers_HStringReference_AddOne(p0: u32) -> u32 {
    let address = crate::resolve(0x660d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase_AddRef(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x66100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase_AddRef(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x66100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase_AddRef(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x66100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z
pub unsafe fn Microsoft_WRL_Details_ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_CanCastTo(this: *mut Microsoft_WRL_Details_ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z
pub unsafe fn CreateAc(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6616c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_PROCESS_INFORMATION@@@Z
pub unsafe fn CreateAcProcess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateIsolatedProcessInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z
pub unsafe fn CreateIsolatedProcessInternal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x663d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z
pub unsafe fn CreateIsolatedProcessToken(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6658c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateIsolationContainerInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_ISO_ISOLATION_OPTIONS@@@Z
pub unsafe fn CreateIsolationContainerInternal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x666a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z
pub unsafe fn CreateNormalProcess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z
pub unsafe fn CreateRac(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z
pub unsafe fn CreateRacProcess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z
pub unsafe fn Microsoft_WRL_Wrappers_HStringReference_CreateReference(this: *mut Microsoft_WRL_Wrappers_HStringReference, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x66e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Wrappers_HStringReference, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z
pub unsafe fn CreateUiRacProcess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z
pub unsafe fn Microsoft_WRL_FtmBase_DisconnectObject(this: *mut Microsoft_WRL_FtmBase, p0: u32) -> i32 {
    let address = crate::resolve(0x671a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z
pub unsafe fn GenerateStringCapabilityVector(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x671c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_STARTUPINFOEXW@@@Z
pub unsafe fn GenerateThreadProcAttributeList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x672c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetManifestProperties@@YAXPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@@Z
pub unsafe fn GetManifestProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x67574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn Microsoft_WRL_FtmBase_GetMarshalSizeMax(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z
pub unsafe fn Microsoft_WRL_FtmBase_GetUnmarshalClass(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z
pub unsafe fn InlineIsEqualGUID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x676ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?LogIfFailedMaxAttempts@@YAXKKJPEBG@Z
pub unsafe fn LogIfFailedMaxAttempts(p0: u32, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x67748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn Microsoft_WRL_FtmBase_MarshalInterface(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x67770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase_QueryInterface(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x677d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase_QueryInterface(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase_QueryInterface(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RaiseException@Details@WRL@Microsoft@@YAXJK@Z
pub unsafe fn Microsoft_WRL_Details_RaiseException(this: *mut Microsoft_WRL_Details, p0: i32, p1: u32) -> () {
    let address = crate::resolve(0x679b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, i32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase_Release(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x679d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_____class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase_Release(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x679d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult___class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase_Release(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x679d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Windows__Foundation__IAsyncActionCompletedHandler__class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z
pub unsafe fn Microsoft_WRL_FtmBase_ReleaseMarshalData(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RestrictTokenIfElevated@@YAJPEAXPEAPEAX@Z
pub unsafe fn RestrictTokenIfElevated(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67a64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RunningInAppContainer@@YA_NXZ
pub unsafe fn RunningInAppContainer() -> bool {
    let address = crate::resolve(0x67c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z
pub unsafe fn Microsoft_WRL_Details_SafeUnknownDecrementReference(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x67ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z
pub unsafe fn Microsoft_WRL_Details_SafeUnknownIncrementReference(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x67cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_FtmBase_UnmarshalInterface(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogAcProcessCreationFailure(p0: i32) -> () {
    let address = crate::resolve(0x680c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogAppContainerCreationFailure(p0: i32) -> () {
    let address = crate::resolve(0x6812c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogAttributeListGenerationError(p0: i32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogContainerNotFoundError(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ
pub unsafe fn IsolationApi_TelemetryHelper_LogCreateIsolatedProcessSuccess() -> () {
    let address = crate::resolve(0x6827c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ
pub unsafe fn IsolationApi_TelemetryHelper_LogCreateIsolationContainerSuccess() -> () {
    let address = crate::resolve(0x682dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogCreateNormalProcessError(p0: i32) -> () {
    let address = crate::resolve(0x6833c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogDeleteContainerError(p0: i32) -> () {
    let address = crate::resolve(0x683a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ
pub unsafe fn IsolationApi_TelemetryHelper_LogDeleteIsolationContainerSuccess() -> () {
    let address = crate::resolve(0x68414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogIsolatedProcessTokenCreationFailure(p0: i32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogRacProcessCreationFailure(p0: i32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x684ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogRestrictedAppContainerCreationFailure(p0: i32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68564);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogUiRacProcessCreationFailure(p0: i32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x685dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z
pub unsafe fn IsolationApi_TelemetryHelper_LogUnknownParsingError(p0: i32) -> () {
    let address = crate::resolve(0x68654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z
pub unsafe fn ScFreeTriggerInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x687a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScMapRpcError@@YAKKK@Z
pub unsafe fn ScMapRpcError(p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x68a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EObjBase@@UEAAPEAXI@Z
pub unsafe fn ObjBase_vector_deleting_destructor(this: *mut ObjBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ObjBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GObjBase@@UEAAPEAXI@Z
pub unsafe fn ObjBase_scalar_deleting_destructor(this: *mut ObjBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ObjBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTextChar@@YAHG@Z
pub unsafe fn IsTextChar(p0: u16) -> i32 {
    let address = crate::resolve(0x6a718);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidChar@@YAHG@Z
pub unsafe fn IsValidChar(p0: u16) -> i32 {
    let address = crate::resolve(0x6a758);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidFirstIdChar@@YAHG@Z
pub unsafe fn IsValidFirstIdChar(p0: u16) -> i32 {
    let address = crate::resolve(0x6a79c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidIdChar@@YAHG@Z
pub unsafe fn IsValidIdChar(p0: u16) -> i32 {
    let address = crate::resolve(0x6a7c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWhitespace@@YAHG@Z
pub unsafe fn IsWhitespace(p0: u16) -> i32 {
    let address = crate::resolve(0x6a80c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?release@ObjBase@@UEAAXXZ
pub unsafe fn ObjBase_release(this: *mut ObjBase) -> () {
    let address = crate::resolve(0x6dbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ObjBase) -> () = ::core::mem::transmute(address);
    f(this)
}


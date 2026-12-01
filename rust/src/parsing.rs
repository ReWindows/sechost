//! FFI bindings for `parsing`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAV1@@Z
pub unsafe fn XmlNode_addContents(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlNode_addContents_2(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlNode_getContents(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getName(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getValue(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlInputBuffer@@UEAA@XZ
pub unsafe fn XmlInputBuffer_XmlInputBuffer(this: *mut XmlInputBuffer) -> () {
    let address = crate::resolve(0x6b65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlParserState@@MEAA@XZ
pub unsafe fn XmlParserState_XmlParserState(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x6b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlStreamProcessor@@MEAA@XZ
pub unsafe fn XmlStreamProcessor_XmlStreamProcessor(this: *mut XmlStreamProcessor) -> () {
    let address = crate::resolve(0x6b6f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_vector_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_scalar_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_vector_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_scalar_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_vector_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_scalar_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?abandonCur@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_abandonCur(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x6b964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlInputBuffer@@SAPEAV1@XZ
pub unsafe fn XmlInputBuffer_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b9a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z
pub unsafe fn XmlStreamProcessor_construct(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6ba34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?eat@XmlInputBuffer@@QEAAXK@Z
pub unsafe fn XmlInputBuffer_eat(this: *mut XmlInputBuffer, p0: u32) -> () {
    let address = crate::resolve(0x6bb18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?eatString@XmlInputBuffer@@QEAAPEAGXZ
pub unsafe fn XmlInputBuffer_eatString(this: *mut XmlInputBuffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6bb58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?eatWhitespace@XmlInputBuffer@@QEAAXXZ
pub unsafe fn XmlInputBuffer_eatWhitespace(this: *mut XmlInputBuffer) -> () {
    let address = crate::resolve(0x6bbfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlAttr_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bc90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlComment_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c1fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlDocument_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c3fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlProcInst_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlTagPair_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ca14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlText_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?popMode@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_popMode(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x6d2ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z
pub unsafe fn XmlInputBuffer_postBuffer(this: *mut XmlInputBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x6d32c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z
pub unsafe fn XmlStreamProcessor_processBuffer(this: *mut XmlStreamProcessor, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x6d460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?reportError@XmlParserState@@QEAAXPEBG@Z
pub unsafe fn XmlParserState_reportError(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ
pub unsafe fn XmlStreamProcessor_retrieveDocument(this: *mut XmlStreamProcessor) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6d660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z
pub unsafe fn XmlParserState_setCur(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlAttr@@UEAA@XZ
pub unsafe fn XmlAttr_XmlAttr(this: *mut XmlAttr) -> () {
    let address = crate::resolve(0x6d7f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlComment@@UEAA@XZ
pub unsafe fn XmlComment_XmlComment(this: *mut XmlComment) -> () {
    let address = crate::resolve(0x6d860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlDocument@@UEAA@XZ
pub unsafe fn XmlDocument_XmlDocument(this: *mut XmlDocument) -> () {
    let address = crate::resolve(0x6d8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlListNode@@QEAA@XZ
pub unsafe fn XmlListNode_XmlListNode(this: *mut XmlListNode) -> () {
    let address = crate::resolve(0x6d8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlNodeSet@@EEAA@XZ
pub unsafe fn XmlNodeSet_XmlNodeSet(this: *mut XmlNodeSet) -> () {
    let address = crate::resolve(0x6d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlProcInst@@UEAA@XZ
pub unsafe fn XmlProcInst_XmlProcInst(this: *mut XmlProcInst) -> () {
    let address = crate::resolve(0x6d940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlTagPair@@UEAA@XZ
pub unsafe fn XmlTagPair_XmlTagPair(this: *mut XmlTagPair) -> () {
    let address = crate::resolve(0x6d9ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlText@@UEAA@XZ
pub unsafe fn XmlText_XmlText(this: *mut XmlText) -> () {
    let address = crate::resolve(0x6da10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_vector_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6da60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_scalar_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6da60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_vector_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6daa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_scalar_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6daa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_vector_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_scalar_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_vector_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6db20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_scalar_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6db20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_vector_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6db60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_scalar_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6db60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_vector_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_scalar_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_vector_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_scalar_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlDocument_addContents(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dc20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlDocument_addContents_2(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlTagPair_addContents(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dc40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlTagPair_addContents_2(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dd40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_addNode(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z
pub unsafe fn XmlNodeSet_addNodeSet(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6de08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@XmlListNode@@QEAAHPEAV1@@Z
pub unsafe fn XmlListNode_append(this: *mut XmlListNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6de98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlDocument@@SAPEAV1@XZ
pub unsafe fn XmlDocument_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6deb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlTagPair@@SAPEAV1@PEAG@Z
pub unsafe fn XmlTagPair_construct(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6df34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?deleteList@XmlListNode@@QEAAXXZ
pub unsafe fn XmlListNode_deleteList(this: *mut XmlListNode) -> () {
    let address = crate::resolve(0x6dfc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlDocument_getContents(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getName(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlProcInst@@UEAAPEBGXZ
pub unsafe fn XmlProcInst_getName(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlTagPair@@UEAAPEBGXZ
pub unsafe fn XmlTagPair_getName(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlTagPair_getContents(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getValue(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getParent@XmlNode@@UEAAPEAV1@XZ
pub unsafe fn XmlNode_getParent(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
pub unsafe fn XmlNodeSet_iteratorNext(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
pub unsafe fn XmlNodeSet_iteratorReset(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e0b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlAttr_output(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlComment_output(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlDocument_output(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlProcInst_output(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlTagPair_output(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlText@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlText_output(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlAttr_shallowCopy(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlComment_shallowCopy(this: *mut XmlComment) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlDocument_shallowCopy(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlProcInst_shallowCopy(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlTagPair_shallowCopy(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlText_shallowCopy(this: *mut XmlText) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlAttr_syncParent(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlComment_syncParent(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlDocument_syncParent(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_syncParent(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlProcInst_syncParent(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlTagPair_syncParent(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlText_syncParent(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6eba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}


//! FFI bindings for `parsing`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAV1@@Z
pub unsafe fn XmlNode_addContents(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlNode_addContents_2(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlNode_getContents(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getName(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getValue(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlInputBuffer@@UEAA@XZ
pub unsafe fn XmlInputBuffer_XmlInputBuffer(this: *mut XmlInputBuffer) -> () {
    let address = crate::resolve(0x68484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlParserState@@MEAA@XZ
pub unsafe fn XmlParserState_XmlParserState(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x684d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlStreamProcessor@@MEAA@XZ
pub unsafe fn XmlStreamProcessor_XmlStreamProcessor(this: *mut XmlStreamProcessor) -> () {
    let address = crate::resolve(0x68520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_vector_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x685b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_scalar_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x685b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_vector_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x685f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_scalar_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x685f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_vector_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x68630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_scalar_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x68630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?abandonCur@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_abandonCur(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x68784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlInputBuffer@@SAPEAV1@XZ
pub unsafe fn XmlInputBuffer_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x687c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z
pub unsafe fn XmlStreamProcessor_construct(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x68854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?eat@XmlInputBuffer@@QEAAXK@Z
pub unsafe fn XmlInputBuffer_eat(this: *mut XmlInputBuffer, p0: u32) -> () {
    let address = crate::resolve(0x6894c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?eatString@XmlInputBuffer@@QEAAPEAGXZ
pub unsafe fn XmlInputBuffer_eatString(this: *mut XmlInputBuffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x68990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?eatWhitespace@XmlInputBuffer@@QEAAXXZ
pub unsafe fn XmlInputBuffer_eatWhitespace(this: *mut XmlInputBuffer) -> () {
    let address = crate::resolve(0x68a34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlAttr_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68acc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlComment_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69034);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlDocument_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlProcInst_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlTagPair_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlText_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69f38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?popMode@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_popMode(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x6a0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z
pub unsafe fn XmlInputBuffer_postBuffer(this: *mut XmlInputBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x6a158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z
pub unsafe fn XmlStreamProcessor_processBuffer(this: *mut XmlStreamProcessor, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x6a298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?reportError@XmlParserState@@QEAAXPEBG@Z
pub unsafe fn XmlParserState_reportError(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6a480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ
pub unsafe fn XmlStreamProcessor_retrieveDocument(this: *mut XmlStreamProcessor) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z
pub unsafe fn XmlParserState_setCur(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6a538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlAttr@@UEAA@XZ
pub unsafe fn XmlAttr_XmlAttr(this: *mut XmlAttr) -> () {
    let address = crate::resolve(0x6a638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlComment@@UEAA@XZ
pub unsafe fn XmlComment_XmlComment(this: *mut XmlComment) -> () {
    let address = crate::resolve(0x6a6a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlDocument@@UEAA@XZ
pub unsafe fn XmlDocument_XmlDocument(this: *mut XmlDocument) -> () {
    let address = crate::resolve(0x6a6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlListNode@@QEAA@XZ
pub unsafe fn XmlListNode_XmlListNode(this: *mut XmlListNode) -> () {
    let address = crate::resolve(0x6a734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlNodeSet@@EEAA@XZ
pub unsafe fn XmlNodeSet_XmlNodeSet(this: *mut XmlNodeSet) -> () {
    let address = crate::resolve(0x6a74c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlProcInst@@UEAA@XZ
pub unsafe fn XmlProcInst_XmlProcInst(this: *mut XmlProcInst) -> () {
    let address = crate::resolve(0x6a784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlTagPair@@UEAA@XZ
pub unsafe fn XmlTagPair_XmlTagPair(this: *mut XmlTagPair) -> () {
    let address = crate::resolve(0x6a7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1XmlText@@UEAA@XZ
pub unsafe fn XmlText_XmlText(this: *mut XmlText) -> () {
    let address = crate::resolve(0x6a854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_vector_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_scalar_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_vector_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_scalar_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_vector_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_scalar_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_vector_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_scalar_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_vector_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_scalar_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_vector_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_scalar_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_vector_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_scalar_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlDocument_addContents(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlDocument_addContents_2(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aa80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlTagPair_addContents(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aa90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlTagPair_addContents_2(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_addNode(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ac04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z
pub unsafe fn XmlNodeSet_addNodeSet(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ac7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@XmlListNode@@QEAAHPEAV1@@Z
pub unsafe fn XmlListNode_append(this: *mut XmlListNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ad20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlDocument@@SAPEAV1@XZ
pub unsafe fn XmlDocument_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6ad40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlTagPair@@SAPEAV1@PEAG@Z
pub unsafe fn XmlTagPair_construct(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6adc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?deleteList@XmlListNode@@QEAAXXZ
pub unsafe fn XmlListNode_deleteList(this: *mut XmlListNode) -> () {
    let address = crate::resolve(0x6ae60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlDocument_getContents(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aeb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getName(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aeb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlProcInst@@UEAAPEBGXZ
pub unsafe fn XmlProcInst_getName(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aeb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlTagPair@@UEAAPEBGXZ
pub unsafe fn XmlTagPair_getName(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aeb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlTagPair_getContents(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getValue(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getParent@XmlNode@@UEAAPEAV1@XZ
pub unsafe fn XmlNode_getParent(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
pub unsafe fn XmlNodeSet_iteratorNext(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6af40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
pub unsafe fn XmlNodeSet_iteratorReset(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6af6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlAttr_output(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6af90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlComment_output(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlDocument_output(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlProcInst_output(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlTagPair_output(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlText@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlText_output(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlAttr_shallowCopy(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlComment_shallowCopy(this: *mut XmlComment) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlDocument_shallowCopy(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlProcInst_shallowCopy(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlTagPair_shallowCopy(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlText_shallowCopy(this: *mut XmlText) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlAttr_syncParent(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlComment_syncParent(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlDocument_syncParent(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_syncParent(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlProcInst_syncParent(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlTagPair_syncParent(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlText_syncParent(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6baa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}


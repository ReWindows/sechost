//! FFI bindings for `parsing`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAV1@@Z
pub unsafe fn XmlNode_addContents(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x185d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlNode_addContents_2(this: *mut XmlNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x185d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlNode_getContents(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x185d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getName(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x185d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlNode@@UEAAPEBGXZ
pub unsafe fn XmlNode_getValue(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x185d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlDocument_getContents(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getName(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlProcInst@@UEAAPEBGXZ
pub unsafe fn XmlProcInst_getName(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getName@XmlTagPair@@UEAAPEBGXZ
pub unsafe fn XmlTagPair_getName(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ
pub unsafe fn XmlTagPair_getContents(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getValue@XmlAttr@@UEAAPEBGXZ
pub unsafe fn XmlAttr_getValue(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getParent@XmlNode@@UEAAPEAV1@XZ
pub unsafe fn XmlNode_getParent(this: *mut XmlNode) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNode) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_vector_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5df30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlInputBuffer@@UEAAPEAXI@Z
pub unsafe fn XmlInputBuffer_scalar_deleting_destructor(this: *mut XmlInputBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5df30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_vector_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5df90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlParserState@@MEAAPEAXI@Z
pub unsafe fn XmlParserState_scalar_deleting_destructor(this: *mut XmlParserState, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5df90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_vector_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlStreamProcessor@@MEAAPEAXI@Z
pub unsafe fn XmlStreamProcessor_scalar_deleting_destructor(this: *mut XmlStreamProcessor, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?abandonCur@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_abandonCur(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x5e198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlInputBuffer@@SAPEAV1@XZ
pub unsafe fn XmlInputBuffer_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5e1dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z
pub unsafe fn XmlStreamProcessor_construct(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5e26c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?eat@XmlInputBuffer@@QEAAXK@Z
pub unsafe fn XmlInputBuffer_eat(this: *mut XmlInputBuffer, p0: u32) -> () {
    let address = crate::resolve(0x5e358);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?eatString@XmlInputBuffer@@QEAAPEAGXZ
pub unsafe fn XmlInputBuffer_eatString(this: *mut XmlInputBuffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5e398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?eatWhitespace@XmlInputBuffer@@QEAAXXZ
pub unsafe fn XmlInputBuffer_eatWhitespace(this: *mut XmlInputBuffer) -> () {
    let address = crate::resolve(0x5e43c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlAttr_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlComment_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ea4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlDocument_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ec48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlProcInst_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ee4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
pub unsafe fn XmlTagPair_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
pub unsafe fn XmlText_parsePassive(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?popMode@XmlParserState@@QEAAXXZ
pub unsafe fn XmlParserState_popMode(this: *mut XmlParserState) -> () {
    let address = crate::resolve(0x5fb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z
pub unsafe fn XmlInputBuffer_postBuffer(this: *mut XmlInputBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5fbb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlInputBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z
pub unsafe fn XmlStreamProcessor_processBuffer(this: *mut XmlStreamProcessor, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5fcec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?reportError@XmlParserState@@QEAAXPEBG@Z
pub unsafe fn XmlParserState_reportError(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5fea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ
pub unsafe fn XmlStreamProcessor_retrieveDocument(this: *mut XmlStreamProcessor) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5febc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlStreamProcessor) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z
pub unsafe fn XmlParserState_setCur(this: *mut XmlParserState, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5ff58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlParserState, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_vector_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlAttr@@UEAAPEAXI@Z
pub unsafe fn XmlAttr_scalar_deleting_destructor(this: *mut XmlAttr, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_vector_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlComment@@UEAAPEAXI@Z
pub unsafe fn XmlComment_scalar_deleting_destructor(this: *mut XmlComment, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_vector_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlDocument@@UEAAPEAXI@Z
pub unsafe fn XmlDocument_scalar_deleting_destructor(this: *mut XmlDocument, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_vector_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x601e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlNodeSet@@EEAAPEAXI@Z
pub unsafe fn XmlNodeSet_scalar_deleting_destructor(this: *mut XmlNodeSet, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x601e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_vector_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlProcInst@@UEAAPEAXI@Z
pub unsafe fn XmlProcInst_scalar_deleting_destructor(this: *mut XmlProcInst, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_vector_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x602d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlTagPair@@UEAAPEAXI@Z
pub unsafe fn XmlTagPair_scalar_deleting_destructor(this: *mut XmlTagPair, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x602d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_vector_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GXmlText@@UEAAPEAXI@Z
pub unsafe fn XmlText_scalar_deleting_destructor(this: *mut XmlText, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlDocument_addContents(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x603c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlDocument_addContents_2(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x603d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlTagPair_addContents(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x603e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z
pub unsafe fn XmlTagPair_addContents_2(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x604f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_addNode(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6054c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z
pub unsafe fn XmlNodeSet_addNodeSet(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x605c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@XmlListNode@@QEAAHPEAV1@@Z
pub unsafe fn XmlListNode_append(this: *mut XmlListNode, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6065c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlDocument@@SAPEAV1@XZ
pub unsafe fn XmlDocument_construct() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?construct@XmlTagPair@@SAPEAV1@PEAG@Z
pub unsafe fn XmlTagPair_construct(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6070c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?deleteList@XmlListNode@@QEAAXXZ
pub unsafe fn XmlListNode_deleteList(this: *mut XmlListNode) -> () {
    let address = crate::resolve(0x607b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlListNode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
pub unsafe fn XmlNodeSet_iteratorNext(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x607f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlAttr_output(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlComment_output(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x608b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlDocument_output(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlProcInst_output(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlTagPair_output(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?output@XmlText@@UEAAHP6AHPEBG@Z@Z
pub unsafe fn XmlText_output(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlAttr_shallowCopy(this: *mut XmlAttr) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlComment_shallowCopy(this: *mut XmlComment) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlDocument_shallowCopy(this: *mut XmlDocument) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlProcInst_shallowCopy(this: *mut XmlProcInst) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlTagPair_shallowCopy(this: *mut XmlTagPair) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ
pub unsafe fn XmlText_shallowCopy(this: *mut XmlText) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlAttr_syncParent(this: *mut XmlAttr, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlAttr, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlComment_syncParent(this: *mut XmlComment, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlComment, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlDocument_syncParent(this: *mut XmlDocument, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlDocument, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z
pub unsafe fn XmlNodeSet_syncParent(this: *mut XmlNodeSet, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x61080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlNodeSet, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlProcInst_syncParent(this: *mut XmlProcInst, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x61180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlProcInst, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlTagPair_syncParent(this: *mut XmlTagPair, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x61270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlTagPair, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z
pub unsafe fn XmlText_syncParent(this: *mut XmlText, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x61380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut XmlText, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}


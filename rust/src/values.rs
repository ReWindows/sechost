//! FFI bindings for `values`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_ClearList(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () {
    let address = crate::resolve(0x25588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$unordered_map@U_GUID@@U1@UEtwpGuidHash@@U?$equal_to@U_GUID@@@utl@@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@4@@utl@@QEAA@XZ
pub unsafe fn utl_unordered_map_struct__GUID__struct__GUID__struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_unordered_map_struct__GUID__struct__GUID__struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID() -> () {
    let address = crate::resolve(0x28b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@IEAA@XZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0() -> () {
    let address = crate::resolve(0x28b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_FreeBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_FreeBuckets(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () {
    let address = crate::resolve(0x292b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$_UninitializedAllocation@V?$allocator@U?$_HashNode@U?$pair@$$CBU_GUID@@U1@@utl@@@utl@@@utl@@@utl@@QEAA@XZ
pub unsafe fn utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct__GUID_const__struct__GUID_UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct__GUID_const__struct__GUID(this: *mut utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct__GUID_const__struct__GUID) -> () {
    let address = crate::resolve(0x4eb38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__UninitializedAllocation_class_utl__allocator_struct_utl___HashNode_struct_utl__pair_struct__GUID_const__struct__GUID) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_InitBuckets(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () {
    let address = crate::resolve(0x52278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_Rehash(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0, p0: u8) -> bool {
    let address = crate::resolve(0x52470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0, u8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}


//! FFI bindings for `values`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "sechost", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_ClearList(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () {
    let address = crate::resolve(0x11d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_InitBuckets(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () {
    let address = crate::resolve(0x2871c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z
pub unsafe fn utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0_Rehash(this: *mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0, p0: u8) -> bool {
    let address = crate::resolve(0x287e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut utl__HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___struct_EtwpGuidHash__struct_utl__equal_to_struct__GUID___class_utl__allocator_struct_utl__pair_struct__GUID_const__struct__GUID_____0, u8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}


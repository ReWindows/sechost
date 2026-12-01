// Windissect exact-build RVA call helpers. DO NOT EDIT.
// Configure set_resolver() with a loader that validates the expected build.
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdlib>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed direct calls currently require the Windows x64 ABI"
#endif

namespace windissect_calls {
using ResolveRva = const void* (*)(std::uint32_t);
#if defined(_WIN32)
extern "C" __declspec(dllimport) void* __stdcall GetModuleHandleW(const wchar_t*);
[[nodiscard]] inline const void* default_resolver(std::uint32_t rva) {
static constexpr wchar_t module_name[12] = {0x0073, 0x0065, 0x0063, 0x0068, 0x006F, 0x0073, 0x0074, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000};
const auto base = static_cast<const std::uint8_t*>(GetModuleHandleW(module_name));
if (base == nullptr) return nullptr;
const auto pe = *reinterpret_cast<const std::uint32_t*>(base + 0x3c);
const auto live_timestamp = *reinterpret_cast<const std::uint32_t*>(base + pe + 8);
const auto image_size = *reinterpret_cast<const std::uint32_t*>(base + pe + 80);
if (live_timestamp != 2145318843U || rva >= image_size) return nullptr;
return base + rva;
}
inline ResolveRva resolver = nullptr; // Explicit identity/lifetime-validating resolver required.
#else
inline ResolveRva resolver = nullptr;
#endif
inline void set_resolver(ResolveRva value) noexcept { resolver = value; }
[[nodiscard]] inline const void* require(std::uint32_t rva) {
if (resolver == nullptr) std::abort();
const void* address = resolver(rva);
if (address == nullptr) std::abort();
return address;
}
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "2fb464ec5efad46b8f7ca575267970c00ad37161132fc53b881f3fdc64383800"; }

// RVA 0x2434; ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetupRealTimeContext(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2434U)));
    return target(p0);
}

// RVA 0x3298; ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpAllocateTraceHandle(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3298U)));
    return target(p0);
}

// RVA 0x3450; ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfo(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3450U)));
    return target(p0, p1);
}

// RVA 0x4270; ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z; PDB internal.
inline void global_EtwpDoEventCallbacks(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4270U)));
    target(p0, p1);
}

// RVA 0x44C4; ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
inline void global_EtwpCleanupTraceLog(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C4U)));
    target(p0, p1);
}

// RVA 0x4724; ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessLogHeader(void* p0, std::uint32_t p1, std::uint8_t p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4724U)));
    return target(p0, p1, p2);
}

// RVA 0x514C; ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpHeapCreate(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x514CU)));
    return target(p0);
}

// RVA 0x53F0; ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCalculateMaxStreams(std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F0U)));
    return target(p0, p1);
}

// RVA 0x547C; ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapPop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x547CU)));
    target(p0);
}

// RVA 0x54B0; ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapResortFromTop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B0U)));
    target(p0);
}

// RVA 0x587C; ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpFreeTraceContextWithLock(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x587CU)));
    target(p0);
}

// RVA 0x5990; ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6ff6b228e1326320(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5990U)));
    target(self);
}

// RVA 0x59D4; ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpCleanupStreamList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D4U)));
    target(p0);
}

// RVA 0x5C8C; ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpLookupNextBufferIndex(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C8CU)));
    return target(p0);
}

// RVA 0x5EF0; ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTable(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EF0U)));
    return target(p0);
}

// RVA 0x61D0; ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetNextEvent(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint8_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x63A0; ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpInsertBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63A0U)));
    target(p0, p1);
}

// RVA 0x6568; ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAddFileStream(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6568U)));
    return target(p0, p1);
}

// RVA 0x67E0; ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCurrentBuffer(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E0U)));
    return target(p0, p1);
}

// RVA 0x7404; ?EtwpCacheMaxLogger@@YAXXZ; PDB internal.
inline void global_EtwpCacheMaxLogger() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7404U)));
    target();
}

// RVA 0x746C; ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStartLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x746CU)));
    return target(p0, p1, p2);
}

// RVA 0x756C; ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z; PDB internal.
inline void global_EtwpCopyInfoToProperties(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756CU)));
    target(p0, p1);
}

// RVA 0x7620; ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateLogFileMode(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7620U)));
    return target(p0, p1);
}

// RVA 0x7714; ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpCopyPropertiesToInfo(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7714U)));
    target(p0, p1);
}

// RVA 0x77B0; ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckFlagExtensions(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77B0U)));
    return target(p0, p1);
}

// RVA 0x78AC; ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyFlagExtensions(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78ACU)));
    return target(p0, p1, p2);
}

// RVA 0x8354; ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckForEnoughFreeSpace(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8354U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x8618; ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpUpdateLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8618U)));
    return target(p0, p1, p2);
}

// RVA 0x8694; ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStopLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8694U)));
    return target(p0, p1, p2);
}

// RVA 0x89FC; ?EtwpQueryAllTraces@@YAKPEAPEAU_EVENT_TRACE_PROPERTIES@@KPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryAllTraces(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89FCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x99A8; ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpFlushLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99A8U)));
    return target(p0, p1, p2);
}

// RVA 0x9CA4; ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA4U)));
    return target(p0, p1, p2);
}

// RVA 0x9F7C; ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpFixupLoggerStrings(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F7CU)));
    target(p0);
}

// RVA 0xA048; ?EtwpIsPathExpandableW@@YAEPEBG@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableW(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA048U)));
    return target(p0);
}

// RVA 0xA0A0; ?EtwpRegOpenKey@@YAJPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRegOpenKey(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0A0U)));
    return target(p0, p1);
}

// RVA 0xACA0; ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableW(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACA0U)));
    return target(p0, p1);
}

// RVA 0xAE30; ?ScCheckServiceSids@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCheckServiceSids() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE30U)));
    return target();
}

// RVA 0xB9A0; ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScProcessServiceHandleClose(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9A0U)));
    return target(p0, p1);
}

// RVA 0xC1A0; ?ScWaitForStart@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScWaitForStart() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC1A0U)));
    return target();
}

// RVA 0xC300; ?ScClientBindToLocalMachineUsingAlpc@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToLocalMachineUsingAlpc(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC300U)));
    return target(p0);
}

// RVA 0xC4DC; ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScOpenServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4DCU)));
    return target(p0);
}

// RVA 0xC590; ?ScDispatcherLoop@@YAXPEAPEAX@Z; PDB internal.
inline void global_ScDispatcherLoop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC590U)));
    target(p0);
}

// RVA 0xD590; ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventRecord(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD590U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xE6AC; ?EtwpReadSpecialHeaderEvents@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpReadSpecialHeaderEvents(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE6ACU)));
    return target(p0, p1, p2);
}

// RVA 0xEBA0; ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventTrace(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEBA0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xF5A0; ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateCurrentTime(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF5A0U)));
    target(p0, p1, p2);
}

// RVA 0x18030; ?EtwpAddBufferToStream@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpAddBufferToStream(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18030U)));
    target(p0, p1);
}

// RVA 0x1A080; ?EtwpAdvanceToNextBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A080U)));
    return target(p0);
}

// RVA 0x1A530; ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEventEx(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A530U)));
    return target(p0);
}

// RVA 0x1A7D4; ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetNextBuffer(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A7D4U)));
    return target(p0);
}

// RVA 0x1AA00; ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpUpdateStreamQpcDelta(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA00U)));
    target(p0);
}

// RVA 0x1AAB4; ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AAB4U)));
    return target(p0, p1);
}

// RVA 0x1AB20; ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBufferInPlace(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB20U)));
    return target(p0, p1);
}

// RVA 0x1B9D8; ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScQueryServiceConfigEx(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x1BAE0; ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpHeapPush(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAE0U)));
    target(p0, p1);
}

// RVA 0x1BCA0; ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetEventSequence(void* p0, void* p1, void* p2) {
    using Fn = std::uint8_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCA0U)));
    return target(p0, p1, p2);
}

// RVA 0x1BF08; ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpUpdateBufferEntryQpcDelta(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF08U)));
    target(p0, p1);
}

// RVA 0x1BF90; ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsQpcDeltaEvent(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF90U)));
    return target(p0);
}

// RVA 0x1E2A0; ?EtwGetExtendedSystemHeaderSize@@YAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwGetExtendedSystemHeaderSize(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E2A0U)));
    return target(p0);
}

// RVA 0x1E3A0; ?EtwpRemovePlaybackEngineBufferReference@@YAJPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRemovePlaybackEngineBufferReference(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E3A0U)));
    return target(p0, p1);
}

// RVA 0x1E6F0; ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChangeLight(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E6F0U)));
    return target(p0, p1, p2);
}

// RVA 0x1F254; ?EtwpFreeRtBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeRtBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F254U)));
    target(p0, p1);
}

// RVA 0x1F3FC; ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetDispatchEntry(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F3FCU)));
    return target(p0, p1);
}

// RVA 0x20274; ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpValidateBuffer(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20274U)));
    return target(p0, p1);
}

// RVA 0x20B58; ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B58U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x216E4; ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustSidState(void* p0, std::int32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x216E4U)));
    return target(p0, p1, p2);
}

// RVA 0x225D4; ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChange(void* p0, std::int32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x225D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x22B2C; ?ScGetClientProcessIdentifier@@YAKPEAUSC_HANDLE__@@PEAT_USERVICE_NOTIFY_CLIENT_IDENTIFIERS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetClientProcessIdentifier(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22B2CU)));
    return target(p0, p1, p2);
}

// RVA 0x22DB0; ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22DB0U)));
    target(p0, p1);
}

// RVA 0x235A4; ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustServiceMainThreadPriority(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x235A4U)));
    return target(p0);
}

// RVA 0x236C0; ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateFilterDescriptors(std::uint8_t p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint8_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x236C0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2412C; ?EtwpCleanupRealTimeState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupRealTimeState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2412CU)));
    target(p0);
}

// RVA 0x24CDC; ?ScNotifyNdr@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyNdr() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CDCU)));
    return target();
}

// RVA 0x24D70; ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z; PDB internal.
inline void global_ScNotifyServiceStatusChangeApc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24D70U)));
    target(p0, p1, p2);
}

// RVA 0x24ED4; ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpSysConfigRundown(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24ED4U)));
    return target(p0, p1);
}

// RVA 0x252C0; ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScReadServiceAliasFromRegistry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x252C0U)));
    return target(p0, p1, p2);
}

// RVA 0x25684; ??$guid_to_string_upper@G@tlx@@YAXPEAGAEBU_GUID@@_N@Z; PDB internal.
inline void tlx_guid_to_string_upper_unsigned_short(void* self, void* p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25684U)));
    target(self, p0, p1, p2);
}

// RVA 0x25BC4; ?IsBufferFromBufferCacheSpace@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_IsBufferFromBufferCacheSpace(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25BC4U)));
    return target(p0, p1);
}

// RVA 0x25C04; ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCopyTriggerInfo(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25C04U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x25E08; ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateTimeMultipler(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25E08U)));
    target(p0);
}

// RVA 0x2742C; ?_Uninit@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAAXXZ; PDB internal.
inline void vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_769d83d8e24c9cf9(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2742CU)));
    target(self);
}

// RVA 0x279E0; ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadA(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x279E0U)));
    return target(p0);
}

// RVA 0x279E0; ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadW(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x279E0U)));
    return target(p0);
}

// RVA 0x27E38; ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCloseServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27E38U)));
    return target(p0);
}

// RVA 0x27E90; ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z; PDB internal.
inline void global_EtwpDefaultEventCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27E90U)));
    target(p0);
}

// RVA 0x281D8; ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z; PDB internal.
inline void global_EtwpCopyLogHeader(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x281D8U)));
    target(p0, p1, p2, p3);
}

// RVA 0x284F4; ?EtwpQueryRealTimeTraceProperties@@YAKPEAGPEAU_REALTIME_TRACE_PROPERTIES@@PEAK2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryRealTimeTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x284F4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x286A4; ?EtwpDecompressBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEAEK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBuffer(void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x286A4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x286F4; ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetLastBufferWithMarker(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x286F4U)));
    return target(p0);
}

// RVA 0x28894; ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpDecompressStreamBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28894U)));
    return target(p0);
}

// RVA 0x289B0; ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEvent(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x289B0U)));
    return target(p0);
}

// RVA 0x29158; ?_FreeBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__95200ec8f55c53e3(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29158U)));
    target(self);
}

// RVA 0x29158; ?_FreeBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6f5cac9872eab98c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29158U)));
    target(self);
}

// RVA 0x298D4; ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScConvertToUnicode(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x298D4U)));
    return target(p0, p1);
}

// RVA 0x29C68; ?EtwpDoBufferCallback2@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback2(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29C68U)));
    return target(p0, p1);
}

// RVA 0x29FB4; ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_ETL_VER_LESS_THAN_1_3(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29FB4U)));
    return target(p0);
}

// RVA 0x2A538; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A538U)));
    target(p0);
}

// RVA 0x2A538; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A538U)));
    target(p0);
}

// RVA 0x2BE84; ?MemoryFree@@YAXPEAX@Z; PDB internal.
inline void global_MemoryFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BE84U)));
    target(p0);
}

// RVA 0x2DA40; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA40U)));
    return target();
}

// RVA 0x47BC0; ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsA(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47BC0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x47BF0; ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsW(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47BF0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x47C84; ?OpenSCManagerLegacy@@YAKPEBG0KHPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_OpenSCManagerLegacy(const void* p0, const void* p1, std::uint32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(const void*, const void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47C84U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4A690; ?ScCompareServiceTags@@YAHPEAXPEBX1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScCompareServiceTags(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A690U)));
    return target(p0, p1, p2);
}

// RVA 0x4A6B8; ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableA(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A6B8U)));
    return target(p0, p1);
}

// RVA 0x4A894; ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetServiceTagsReferencingModule(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A894U)));
    return target(p0, p1, p2);
}

// RVA 0x4A9B8; ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScLowerThreadPriorityAndResume(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9B8U)));
    return target(p0, p1);
}

// RVA 0x4AE50; ?ScClientBindToServerLegacy@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerLegacy(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AE50U)));
    return target(p0, p1);
}

// RVA 0x4AF50; ?ScClientBindToServerUsingNamedPipes@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingNamedPipes(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF50U)));
    return target(p0, p1);
}

// RVA 0x4AFEC; ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingTCP(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AFECU)));
    return target(p0, p1);
}

// RVA 0x4B1E0; ?ScClientCanonicalizeServerName@@YAKPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientCanonicalizeServerName(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B1E0U)));
    return target(p0, p1);
}

// RVA 0x4B3D0; ?ScClientInitLegacyBindTlsSlot@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientInitLegacyBindTlsSlot() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B3D0U)));
    return target();
}

// RVA 0x4B458; ?ScClientMarkServerAsNeedingNamedPipeFallback@@YAXPEAXH@Z; PDB internal.
inline void global_ScClientMarkServerAsNeedingNamedPipeFallback(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B458U)));
    target(p0, p1);
}

// RVA 0x4B5B0; ?ScClientRetrieveTCPConnectTimeoutOnceCallback@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientRetrieveTCPConnectTimeoutOnceCallback(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B5B0U)));
    return target(p0, p1, p2);
}

// RVA 0x4B684; ?ScLookupServerName@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScLookupServerName(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B684U)));
    return target(p0);
}

// RVA 0x4B874; ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z; PDB internal.
inline void global_ScAddCreatedDeletedServiceNames(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B874U)));
    target(p0, p1, p2);
}

// RVA 0x4B9E8; ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScAddRemoveCallbackPendingBlock(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B9E8U)));
    return target(p0, p1, p2);
}

// RVA 0x4BAE0; ?ScApcNotifyCallback@@YAXPEAX00@Z; PDB internal.
inline void global_ScApcNotifyCallback(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAE0U)));
    target(p0, p1, p2);
}

// RVA 0x4BB8C; ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScCleanupNotifyList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB8CU)));
    target(p0);
}

// RVA 0x4BC3C; ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z; PDB internal.
inline void global_ScCommonNotifyCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC3CU)));
    target(p0);
}

// RVA 0x4BE5C; ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyList(void* p0, void* p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE5CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4C104; ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyResults(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C104U)));
    return target(p0, p1, p2);
}

// RVA 0x4C2A0; ?ScGetNotifyThread@@YAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2A0U)));
    return target(p0);
}

// RVA 0x4C3C0; ?ScInitializeNotify@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitializeNotify() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C3C0U)));
    return target();
}

// RVA 0x4C438; ?ScIsCallbackPending@@YAHPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScIsCallbackPending(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C438U)));
    return target(p0);
}

// RVA 0x4C5EC; ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScNotifyThreadCallback(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C5ECU)));
    target(p0, p1);
}

// RVA 0x4C7D8; ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z; PDB internal.
inline void global_ScRundownNotifyList(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7D8U)));
    target(p0, p1);
}

// RVA 0x4CF50; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF50U)));
    target(p0, p1, p2);
}

// RVA 0x4CF60; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF60U)));
    target(p0);
}

// RVA 0x4CF90; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF90U)));
    target(p0);
}

// RVA 0x4CFC0; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CFC0U)));
    target(p0, p1, p2);
}

// RVA 0x4D030; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D030U)));
    target(p0);
}

// RVA 0x4D050; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D050U)));
    target(p0, p1, p2);
}

// RVA 0x4D0B0; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0B0U)));
    target(p0);
}

// RVA 0x4D0D0; ??$_FindFirst@U_FindFirstFind@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@PEBUETW_BUFFER_HEADER@@@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEBA?AU_FindFirstFind@01@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__69ef23468e63f357(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0D0U)));
    return target(self, p0);
}

// RVA 0x4D224; ??$_PushBackOne2@AEBQEBU_WMI_BUFFER_HEADER@@@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAA_NAEBQEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline bool vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_3fed74b8da04bb7b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D224U)));
    return target(self, p0);
}

// RVA 0x4D2D4; ??$_TryEmplace@AEBQEBUETW_BUFFER_HEADER@@AEA_KH@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@IEAA?AU?$pair@V?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@utl@@_N@1@AEBQEBUETW_BUFFER_HEADER@@AEA_K$$QEAH@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__c728888656887dc4(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D2D4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D51C; ??$find@X@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@1@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__8be3d2d4786e0fc1(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D51CU)));
    return target(self, p0);
}

// RVA 0x4D568; ??$string_to_guid@PEAG@tlx@@YAPEAGPEAU_GUID@@AEBQEAG@Z; PDB internal.
[[nodiscard]] inline void* tlx_string_to_guid_unsigned_short(void* self, void* p0, const void* p1) {
    using Fn = void* (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D568U)));
    return target(self, p0, p1);
}

// RVA 0x4E5C8; ?EtwpCopyLogfileInfoFromOptions@@YAKPEAU_TRACELOG_CONTEXT@@PEBUETW_OPEN_TRACE_OPTIONS@@PEBG2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfoFromOptions(void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E5C8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x4E738; ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCallbackRoutine(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E738U)));
    return target(p0);
}

// RVA 0x4E7B4; ?EtwpIsXboxGameCore@@YAEXZ; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsXboxGameCore() {
    using Fn = std::uint8_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E7B4U)));
    return target();
}

// RVA 0x4E894; ?EtwpProcessHeaderBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessHeaderBuffer(void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E894U)));
    return target(p0, p1);
}

// RVA 0x50FD8; ?_FindInsertPos@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AU_InsertPosResult@12@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__7833b5514cd566ae(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50FD8U)));
    return target(self, p0);
}

// RVA 0x5133C; ?_InitBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ad66c45285ac5d2b(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5133CU)));
    target(self);
}

// RVA 0x51384; ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_486ea0db29f02bd8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51384U)));
    target(self);
}

// RVA 0x513C8; ?_InsertAt@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@AEBU_InsertPosResult@12@PEAU?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ee75a8142327e56a(void* self, const void* p0, const void* p1) {
    using Fn = const void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x513C8U)));
    return target(self, p0, p1);
}

// RVA 0x5147C; ?_Rehash@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__4bb7a95d53043ac3(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5147CU)));
    return target(self, p0);
}

// RVA 0x51588; ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_8e95d39c8dc869c2(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51588U)));
    return target(self, p0);
}

// RVA 0x5180C; ?erase@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@V?$_DlistConstIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__e3f08e74a089f015(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5180CU)));
    return target(self, p0);
}

// RVA 0x518A8; ?hex_to_u4@tlx@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t tlx_hex_to_u4(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x518A8U)));
    return target(self, p0);
}

// RVA 0x53ACC; ?EtwpIsPathExpandableA@@YAEPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableA(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53ACCU)));
    return target(p0);
}

// RVA 0x54A8C; ?EtwpAdvanceToNextBufferInBufferStream@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBufferInBufferStream(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A8CU)));
    return target(p0);
}

// RVA 0x54BEC; ?EtwpCleanupBufferStreamState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupBufferStreamState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54BECU)));
    target(p0);
}

// RVA 0x54E38; ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateHeaderEventForRealtime(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E38U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x54FA8; ?EtwpGenerateLogHeaderForRealtime@@YAKPEAU_EVENT_TRACE_PROPERTIES@@KPEAU_TRACE_LOGFILE_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateLogHeaderForRealtime(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54FA8U)));
    return target(p0, p1, p2);
}

// RVA 0x55164; ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpGetTimeZoneInformation(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55164U)));
    return target(p0);
}

// RVA 0x5560C; ?EtwpQueryMaximumProcessors@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryMaximumProcessors() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5560CU)));
    return target();
}

// RVA 0x55664; ?EtwpRealTimeDisconnect@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpRealTimeDisconnect(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55664U)));
    target(p0);
}

// RVA 0x556B4; ?Pop@ETWP_BUFFER_QUEUE@@QEAAPEBU_WMI_BUFFER_HEADER@@XZ; PDB internal.
[[nodiscard]] inline const void* ETWP_BUFFER_QUEUE_Pop(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x556B4U)));
    return target(self);
}

// RVA 0x55744; ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z; PDB internal.
inline void global_EtwpAddSystemExtendedItems(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55744U)));
    target(p0, p1, p2, p3);
}

// RVA 0x55838; ?EtwpGetFreeBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetFreeBuffer(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55838U)));
    return target(p0);
}

// RVA 0x55878; ?EtwpGuidToGroup@@YAEPEBU_GUID@@PEAE@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGuidToGroup(const void* p0, void* p1) {
    using Fn = std::uint8_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55878U)));
    return target(p0, p1);
}

// RVA 0x56360; ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupCompression(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56360U)));
    target(p0);
}

// RVA 0x563BC; ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpInitializeCompression(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x563BCU)));
    return target(p0);
}

// RVA 0x56450; ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpIncrementLoggerFile(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56450U)));
    return target(p0, p1, p2);
}

// RVA 0x564CC; ?EtwpRealtimeTransition@@YAKPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpRealtimeTransition(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x564CCU)));
    return target(p0);
}

// RVA 0x56538; ?EtwpChangePrivs@@YAKEPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpChangePrivs(std::uint8_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56538U)));
    return target(p0, p1);
}

// RVA 0x56690; ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGuidToString(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void* (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56690U)));
    return target(p0, p1, p2);
}

// RVA 0x56744; ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetOrAddAce(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, std::uint8_t p4) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56744U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x569C0; ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetWmiGuidSecurity(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569C0U)));
    return target(p0, p1, p2);
}

// RVA 0x56D50; ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTableCompressedBufferingMode(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D50U)));
    return target(p0);
}

// RVA 0x5D4B0; ??$GetPtrAs@D@?$SP@EV?$SP_MEM@E@@@@QEBAPEADXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@E@?$SP@EV?$SP_HLOCAL@E@@@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_HLOCAL_unsigned_char____GetPtrAs_unsigned_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@E@?$SP@EV?$SP_MEM@E@@@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_unsigned_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@G@?$SP@EV?$SP_MEM@E@@@@QEBAPEAGXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_unsigned_short(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@K@?$SP@KV?$SP_MEM@K@@@@QEBAPEAKXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_long__class_SP_MEM_unsigned_long____GetPtrAs_unsigned_long(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@PEAG@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEBAPEAPEAGXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_short____class_SP_MEM_unsigned_short______GetPtrAs_unsigned_short(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4B0; ??$GetPtrAs@X@?$SP@EV?$SP_MEM@E@@@@QEBAPEAXXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_void(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self);
}

// RVA 0x5D4C4; ??4?$SP@EV?$SP_HLOCAL@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_HLOCAL_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4C4U)));
    return target(self, p0);
}

// RVA 0x5D4F4; ??4?$SP@EV?$SP_MEM@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4F4U)));
    return target(self, p0);
}

// RVA 0x5D4F4; ??4?$SP@KV?$SP_MEM@K@@@@QEAAAEAV0@V?$CTypeWrapper@PEAK@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_long__class_SP_MEM_unsigned_long____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4F4U)));
    return target(self, p0);
}

// RVA 0x5D4F4; ??4?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAAEAV0@V?$CTypeWrapper@PEAPEAG@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_short____class_SP_MEM_unsigned_short______operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4F4U)));
    return target(self, p0);
}

// RVA 0x5D560; ?addContents@XmlNode@@UEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D560U)));
    return target(self, p0);
}

// RVA 0x5D560; ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D560U)));
    return target(self, p0);
}

// RVA 0x5D560; ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D560U)));
    return target(self);
}

// RVA 0x5D560; ?getName@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D560U)));
    return target(self);
}

// RVA 0x5D560; ?getValue@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D560U)));
    return target(self);
}

// RVA 0x5D5AC; ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ; PDB internal.
inline void SH_void____class_SH_HANDLE__Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5ACU)));
    target(self);
}

// RVA 0x5D5E0; ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5E0U)));
    target(self);
}

// RVA 0x5D614; ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D614U)));
    target(self);
}

// RVA 0x5D614; ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short__class_SP_MEM_unsigned_short____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D614U)));
    target(self);
}

// RVA 0x5D614; ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D614U)));
    target(self);
}

// RVA 0x5D614; ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D614U)));
    target(self);
}

// RVA 0x5DB94; ?ParseIsolationManifest@@YAJPEBU_UNICODE_STRING@@PEAVIsolationConfig@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationManifest(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB94U)));
    return target(p0, p1, p2);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationMo_a35547056b86afd6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationMod_6ee8036e7e2dbe6d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIAsyncAction@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncAction__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IAsyncInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Private__IComponentStatics2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtend_ad99bf85fa561ab2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@UIVectorStatics@Detail@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__08dba93bcfb7c8ae(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_47c326a19b853acb(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_c61ec637b3b00bad(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5DF8C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_bc2105b915329d92(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF8CU)));
    return target(self);
}

// RVA 0x5E1B4; ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigCapabilityElement(void* p0, bool p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1B4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5E618; ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigConsumesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E618U)));
    return target(p0, p1);
}

// RVA 0x5E8D0; ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E8D0U)));
    return target(p0, p1);
}

// RVA 0x5F2C8; ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerGroupElement(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F2C8U)));
    return target(p0, p1, p2);
}

// RVA 0x5FBEC; ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigIsolationElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBECU)));
    return target(p0, p1);
}

// RVA 0x5FFEC; ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigMitigationsElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FFECU)));
    return target(p0, p1);
}

// RVA 0x601E4; ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigOptionElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x601E4U)));
    return target(p0, p1);
}

// RVA 0x6104C; ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* IsolationContainer_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6104CU)));
    return target(self, p0);
}

// RVA 0x61E78; ?GetPackageCapabilitySid@IsolationContainer@@AEBA_NPEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool IsolationContainer_GetPackageCapabilitySid(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61E78U)));
    return target(self, p0);
}

// RVA 0x629BC; ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z; PDB internal.
inline void IsolationConfig_FreeSidArray(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x629BCU)));
    target(p0, p1);
}

// RVA 0x645C8; ?IsAllAppPackagesSid@Capability@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool Capability_IsAllAppPackagesSid(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645C8U)));
    return target(self);
}

// RVA 0x64C68; ??$CreateExternalVector@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@detail@Internal@Collections@Foundation@Windows@@YAJP8IVectorStatics@Detail@234@EAAJPEAPEAU?$IVector@PEAUHSTRING__@@@234@@ZPEAPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@1234@@Z; PDB internal.
[[nodiscard]] inline std::int32_t detail_CreateExternalVector_struct_HSTRING_____class_Windows__Foundation__Colle_8185467752c3522e(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C68U)));
    return target(self, p0, p1);
}

// RVA 0x64D9C; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__625fd28b970fecc6(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D9CU)));
    return target(self, p0);
}

// RVA 0x64EE8; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__43a7de4a1a415c4a(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64EE8U)));
    return target(self, p0);
}

// RVA 0x65034; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__7ab71f4989ed18e8(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65034U)));
    return target(self, p0);
}

// RVA 0x65958; ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t HStringReference_AddOne(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65958U)));
    return target(p0);
}

// RVA 0x65980; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_38f926c7aac73cf3(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65980U)));
    return target(self);
}

// RVA 0x65980; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_545e999466769551(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65980U)));
    return target(self);
}

// RVA 0x65980; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3edcef847cfff58b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65980U)));
    return target(self);
}

// RVA 0x659A0; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x659EC; ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659ECU)));
    return target(p0);
}

// RVA 0x65AB0; ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAcProcess(void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65AB0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x65C54; ?CreateIsolatedProcessInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessInternal(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C54U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x65E0C; ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65E0CU)));
    return target(p0, p1);
}

// RVA 0x65F28; ?CreateIsolationContainerInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolationContainerInternal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65F28U)));
    return target(p0, p1);
}

// RVA 0x65FD0; ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateNormalProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65FD0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x660B4; ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRac(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x660B4U)));
    return target(p0, p1);
}

// RVA 0x66468; ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRacProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66468U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x6669C; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6669CU)));
    target(self, p0, p1, p2);
}

// RVA 0x666E0; ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateUiRacProcess(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x666E0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66A20; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A20U)));
    return target(self, p0);
}

// RVA 0x66A44; ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateStringCapabilityVector(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A44U)));
    return target(p0, p1);
}

// RVA 0x66B40; ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_STARTUPINFOEXW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateThreadProcAttributeList(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66B40U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66DF4; ?GetManifestProperties@@YAXPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@@Z; PDB internal.
inline void global_GetManifestProperties(const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DF4U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x66EB0; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66EB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66F10; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66F6C; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F6CU)));
    return target(p0, p1);
}

// RVA 0x66FC8; ?LogIfFailedMaxAttempts@@YAXKKJPEBG@Z; PDB internal.
inline void global_LogIfFailedMaxAttempts(std::uint32_t p0, std::uint32_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66FC8U)));
    target(p0, p1, p2, p3);
}

// RVA 0x66FF0; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66FF0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x67050; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_fa1419795a63b0d0(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67050U)));
    return target(self, p0, p1);
}

// RVA 0x670F0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ab1de9b8d543314a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670F0U)));
    return target(self, p0, p1);
}

// RVA 0x67190; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_71c5e446dfd094f8(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67190U)));
    return target(self, p0, p1);
}

// RVA 0x67230; ?RaiseException@Details@WRL@Microsoft@@YAXJK@Z; PDB internal.
inline void Details_RaiseException(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67230U)));
    target(self, p0, p1);
}

// RVA 0x67250; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_699a08daf6e74ed4(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67250U)));
    return target(self);
}

// RVA 0x67250; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_d62c5d7b3e08bce6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67250U)));
    return target(self);
}

// RVA 0x67250; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ac5227fe2a1da7ec(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67250U)));
    return target(self);
}

// RVA 0x672C0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x672C0U)));
    return target(self, p0);
}

// RVA 0x672E4; ?RestrictTokenIfElevated@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RestrictTokenIfElevated(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x672E4U)));
    return target(p0, p1);
}

// RVA 0x674C8; ?RunningInAppContainer@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_RunningInAppContainer() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x674C8U)));
    return target();
}

// RVA 0x67524; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67524U)));
    return target(self, p0);
}

// RVA 0x67550; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67550U)));
    return target(self, p0);
}

// RVA 0x67580; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67580U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67940; ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAcProcessCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67940U)));
    target(p0);
}

// RVA 0x679AC; ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAppContainerCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679ACU)));
    target(p0);
}

// RVA 0x67A18; ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogAttributeListGenerationError(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A18U)));
    target(p0, p1);
}

// RVA 0x67A90; ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z; PDB internal.
inline void TelemetryHelper_LogContainerNotFoundError(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A90U)));
    target(p0);
}

// RVA 0x67AFC; ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolatedProcessSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67AFCU)));
    target();
}

// RVA 0x67B5C; ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B5CU)));
    target();
}

// RVA 0x67BBC; ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogCreateNormalProcessError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67BBCU)));
    target(p0);
}

// RVA 0x67C28; ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogDeleteContainerError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C28U)));
    target(p0);
}

// RVA 0x67C94; ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogDeleteIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C94U)));
    target();
}

// RVA 0x67CF4; ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogIsolatedProcessTokenCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67CF4U)));
    target(p0, p1);
}

// RVA 0x67D6C; ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D6CU)));
    target(p0, p1);
}

// RVA 0x67DE4; ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRestrictedAppContainerCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67DE4U)));
    target(p0, p1);
}

// RVA 0x67E5C; ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogUiRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E5CU)));
    target(p0, p1);
}

// RVA 0x67ED4; ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogUnknownParsingError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67ED4U)));
    target(p0);
}

// RVA 0x68028; ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z; PDB internal.
inline void global_ScFreeTriggerInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68028U)));
    target(p0);
}

// RVA 0x682BC; ?ScMapRpcError@@YAKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScMapRpcError(std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x682BCU)));
    return target(p0, p1);
}

// RVA 0x6A4C8; ?IsTextChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTextChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A4C8U)));
    return target(p0);
}

// RVA 0x6A508; ?IsValidChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A508U)));
    return target(p0);
}

// RVA 0x6A54C; ?IsValidFirstIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidFirstIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A54CU)));
    return target(p0);
}

// RVA 0x6A578; ?IsValidIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A578U)));
    return target(p0);
}

// RVA 0x6A5BC; ?IsWhitespace@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWhitespace(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5BCU)));
    return target(p0);
}

// RVA 0x6A5E4; ?abandonCur@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_abandonCur(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5E4U)));
    target(self);
}

// RVA 0x6A628; ?construct@XmlInputBuffer@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A628U)));
    return target();
}

// RVA 0x6A6B4; ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_construct(void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A6B4U)));
    return target(p0, p1, p2);
}

// RVA 0x6A7AC; ?eat@XmlInputBuffer@@QEAAXK@Z; PDB internal.
inline void XmlInputBuffer_eat(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A7ACU)));
    target(self, p0);
}

// RVA 0x6A7F0; ?eatString@XmlInputBuffer@@QEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_eatString(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A7F0U)));
    return target(self);
}

// RVA 0x6A894; ?eatWhitespace@XmlInputBuffer@@QEAAXXZ; PDB internal.
inline void XmlInputBuffer_eatWhitespace(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A894U)));
    target(self);
}

// RVA 0x6A92C; ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A92CU)));
    return target(p0, p1);
}

// RVA 0x6AE94; ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE94U)));
    return target(p0, p1);
}

// RVA 0x6B098; ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B098U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6B2B8; ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B2B8U)));
    return target(p0, p1);
}

// RVA 0x6B6B0; ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B6B0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6BD98; ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BD98U)));
    return target(p0, p1);
}

// RVA 0x6BF40; ?popMode@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_popMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BF40U)));
    target(self);
}

// RVA 0x6BFB8; ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlInputBuffer_postBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BFB8U)));
    return target(self, p0, p1);
}

// RVA 0x6C0F8; ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlStreamProcessor_processBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C0F8U)));
    return target(self, p0, p1);
}

// RVA 0x6C2E0; ?reportError@XmlParserState@@QEAAXPEBG@Z; PDB internal.
inline void XmlParserState_reportError(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C2E0U)));
    target(self, p0);
}

// RVA 0x6C300; ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_retrieveDocument(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C300U)));
    return target(self);
}

// RVA 0x6C398; ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z; PDB internal.
inline void XmlParserState_setCur(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C398U)));
    target(self, p0);
}

// RVA 0x6C8D0; ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C8D0U)));
    return target(self, p0);
}

// RVA 0x6C8E0; ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C8E0U)));
    return target(self, p0);
}

// RVA 0x6C8F0; ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C8F0U)));
    return target(self, p0);
}

// RVA 0x6CA00; ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA00U)));
    return target(self, p0);
}

// RVA 0x6CA64; ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA64U)));
    return target(self, p0);
}

// RVA 0x6CADC; ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNodeSet(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CADCU)));
    return target(self, p0);
}

// RVA 0x6CB80; ?append@XmlListNode@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlListNode_append(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB80U)));
    return target(self, p0);
}

// RVA 0x6CBA0; ?construct@XmlDocument@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CBA0U)));
    return target();
}

// RVA 0x6CC28; ?construct@XmlTagPair@@SAPEAV1@PEAG@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_construct(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC28U)));
    return target(p0);
}

// RVA 0x6CCC0; ?deleteList@XmlListNode@@QEAAXXZ; PDB internal.
inline void XmlListNode_deleteList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CCC0U)));
    target(self);
}

// RVA 0x6CD10; ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD10U)));
    return target(self);
}

// RVA 0x6CD10; ?getName@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD10U)));
    return target(self);
}

// RVA 0x6CD10; ?getName@XmlProcInst@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlProcInst_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD10U)));
    return target(self);
}

// RVA 0x6CD10; ?getName@XmlTagPair@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlTagPair_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD10U)));
    return target(self);
}

// RVA 0x6CD20; ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD20U)));
    return target(self);
}

// RVA 0x6CD20; ?getValue@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD20U)));
    return target(self);
}

// RVA 0x6CD30; ?getParent@XmlNode@@UEAAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getParent(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD30U)));
    return target(self);
}

// RVA 0x6CDA0; ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorNext(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CDA0U)));
    return target(self, p0);
}

// RVA 0x6CDCC; ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorReset(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CDCCU)));
    return target(self, p0);
}

// RVA 0x6CDF0; ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CDF0U)));
    return target(self, p0);
}

// RVA 0x6CE80; ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CE80U)));
    return target(self, p0);
}

// RVA 0x6CEF0; ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CEF0U)));
    return target(self, p0);
}

// RVA 0x6CF50; ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF50U)));
    return target(self, p0);
}

// RVA 0x6CFE0; ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CFE0U)));
    return target(self, p0);
}

// RVA 0x6D150; ?output@XmlText@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D150U)));
    return target(self, p0);
}

// RVA 0x6D170; ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlAttr_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D170U)));
    return target(self);
}

// RVA 0x6D220; ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlComment_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D220U)));
    return target(self);
}

// RVA 0x6D290; ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D290U)));
    return target(self);
}

// RVA 0x6D2A0; ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlProcInst_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D2A0U)));
    return target(self);
}

// RVA 0x6D350; ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D350U)));
    return target(self);
}

// RVA 0x6D3A0; ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlText_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D3A0U)));
    return target(self);
}

// RVA 0x6D410; ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlAttr_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D410U)));
    return target(self, p0);
}

// RVA 0x6D4F0; ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlComment_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D4F0U)));
    return target(self, p0);
}

// RVA 0x6D580; ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlDocument_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D580U)));
    return target(self, p0);
}

// RVA 0x6D614; ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D614U)));
    return target(self, p0);
}

// RVA 0x6D710; ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlProcInst_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D710U)));
    return target(self, p0);
}

// RVA 0x6D7F0; ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D7F0U)));
    return target(self, p0);
}

// RVA 0x6D900; ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlText_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D900U)));
    return target(self, p0);
}

// RVA 0x6D990; ?release@ObjBase@@UEAAXXZ; PDB internal.
inline void ObjBase_release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D990U)));
    target(self);
}

} // namespace windissect_calls

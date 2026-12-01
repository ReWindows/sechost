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
if (live_timestamp != 4200264145U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "6555f15555d7ed5afefcab6d032ca239803863fd7c69dd5c48c63c4a37303d81"; }

// RVA 0x23A4; ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetLastBufferWithMarker(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23A4U)));
    return target(p0);
}

// RVA 0x24C4; ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetupRealTimeContext(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24C4U)));
    return target(p0);
}

// RVA 0x3444; ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapPop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3444U)));
    target(p0);
}

// RVA 0x3480; ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapResortFromTop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3480U)));
    target(p0);
}

// RVA 0x384C; ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCalculateMaxStreams(std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x384CU)));
    return target(p0, p1);
}

// RVA 0x3B50; ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpHeapCreate(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B50U)));
    return target(p0);
}

// RVA 0x4310; ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z; PDB internal.
inline void global_EtwpDoEventCallbacks(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4310U)));
    target(p0, p1);
}

// RVA 0x4564; ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
inline void global_EtwpCleanupTraceLog(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4564U)));
    target(p0, p1);
}

// RVA 0x47C4; ?EtwpReadSpecialHeaderEvents@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpReadSpecialHeaderEvents(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47C4U)));
    return target(p0, p1, p2);
}

// RVA 0x4B2C; ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessLogHeader(void* p0, std::uint32_t p1, std::uint8_t p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B2CU)));
    return target(p0, p1, p2);
}

// RVA 0x55E0; ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventTrace(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x6150; ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateCurrentTime(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6150U)));
    target(p0, p1, p2);
}

// RVA 0x6298; ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z; PDB internal.
inline void global_EtwpCopyLogHeader(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6298U)));
    target(p0, p1, p2, p3);
}

// RVA 0x635C; ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpFreeTraceContextWithLock(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x635CU)));
    target(p0);
}

// RVA 0x6470; ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6ff6b228e1326320(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6470U)));
    target(self);
}

// RVA 0x64B4; ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpCleanupStreamList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B4U)));
    target(p0);
}

// RVA 0x6928; ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpAllocateTraceHandle(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6928U)));
    return target(p0);
}

// RVA 0x6AE0; ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfo(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE0U)));
    return target(p0, p1);
}

// RVA 0x6C70; ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateTimeMultipler(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C70U)));
    target(p0);
}

// RVA 0x6CF4; ?_Uninit@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAAXXZ; PDB internal.
inline void vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_769d83d8e24c9cf9(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF4U)));
    target(self);
}

// RVA 0x6D20; ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAddFileStream(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D20U)));
    return target(p0, p1);
}

// RVA 0x7210; ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEvent(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7210U)));
    return target(p0);
}

// RVA 0x7A10; ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCurrentBuffer(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A10U)));
    return target(p0, p1);
}

// RVA 0x7E50; ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEventEx(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E50U)));
    return target(p0);
}

// RVA 0x80F4; ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetNextBuffer(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80F4U)));
    return target(p0);
}

// RVA 0x8350; ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpUpdateStreamQpcDelta(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8350U)));
    target(p0);
}

// RVA 0x8404; ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8404U)));
    return target(p0, p1);
}

// RVA 0x8470; ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpHeapPush(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8470U)));
    target(p0, p1);
}

// RVA 0x8664; ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTable(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8664U)));
    return target(p0);
}

// RVA 0x8910; ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetNextEvent(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint8_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8910U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8AE0; ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpInsertBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AE0U)));
    target(p0, p1);
}

// RVA 0x8C4C; ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpValidateBuffer(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C4CU)));
    return target(p0, p1);
}

// RVA 0x8C90; ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetEventSequence(void* p0, void* p1, void* p2) {
    using Fn = std::uint8_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C90U)));
    return target(p0, p1, p2);
}

// RVA 0x11620; ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventRecord(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11620U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x12740; ?EtwpAddBufferToStream@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpAddBufferToStream(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12740U)));
    target(p0, p1);
}

// RVA 0x13834; ?EtwpCacheMaxLogger@@YAXXZ; PDB internal.
inline void global_EtwpCacheMaxLogger() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13834U)));
    target();
}

// RVA 0x1389C; ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStartLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1389CU)));
    return target(p0, p1, p2);
}

// RVA 0x1399C; ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z; PDB internal.
inline void global_EtwpCopyInfoToProperties(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1399CU)));
    target(p0, p1);
}

// RVA 0x13A50; ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateLogFileMode(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13A50U)));
    return target(p0, p1);
}

// RVA 0x13B44; ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpCopyPropertiesToInfo(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13B44U)));
    target(p0, p1);
}

// RVA 0x13BE0; ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckFlagExtensions(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13BE0U)));
    return target(p0, p1);
}

// RVA 0x13CDC; ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyFlagExtensions(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13CDCU)));
    return target(p0, p1, p2);
}

// RVA 0x14784; ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckForEnoughFreeSpace(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14784U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x14A48; ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpUpdateLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A48U)));
    return target(p0, p1, p2);
}

// RVA 0x14AC4; ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStopLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14AC4U)));
    return target(p0, p1, p2);
}

// RVA 0x14E2C; ?EtwpQueryAllTraces@@YAKPEAPEAU_EVENT_TRACE_PROPERTIES@@KPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryAllTraces(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14E2CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x15DD8; ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpFlushLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15DD8U)));
    return target(p0, p1, p2);
}

// RVA 0x160D4; ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x160D4U)));
    return target(p0, p1, p2);
}

// RVA 0x163AC; ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpFixupLoggerStrings(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x163ACU)));
    target(p0);
}

// RVA 0x16478; ?EtwpIsPathExpandableW@@YAEPEBG@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableW(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16478U)));
    return target(p0);
}

// RVA 0x164D0; ?EtwpRegOpenKey@@YAJPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRegOpenKey(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x164D0U)));
    return target(p0, p1);
}

// RVA 0x170D0; ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableW(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x170D0U)));
    return target(p0, p1);
}

// RVA 0x17260; ?ScCheckServiceSids@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCheckServiceSids() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17260U)));
    return target();
}

// RVA 0x17DD0; ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScProcessServiceHandleClose(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17DD0U)));
    return target(p0, p1);
}

// RVA 0x185D0; ?ScWaitForStart@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScWaitForStart() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x185D0U)));
    return target();
}

// RVA 0x18730; ?ScClientBindToLocalMachineUsingAlpc@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToLocalMachineUsingAlpc(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18730U)));
    return target(p0);
}

// RVA 0x1890C; ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScOpenServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1890CU)));
    return target(p0);
}

// RVA 0x189C0; ?ScDispatcherLoop@@YAXPEAPEAX@Z; PDB internal.
inline void global_ScDispatcherLoop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x189C0U)));
    target(p0);
}

// RVA 0x1B120; ?EtwpAdvanceToNextBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B120U)));
    return target(p0);
}

// RVA 0x1B5D0; ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBufferInPlace(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B5D0U)));
    return target(p0, p1);
}

// RVA 0x1C488; ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScQueryServiceConfigEx(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C488U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x1C7A8; ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpUpdateBufferEntryQpcDelta(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C7A8U)));
    target(p0, p1);
}

// RVA 0x1C830; ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsQpcDeltaEvent(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C830U)));
    return target(p0);
}

// RVA 0x1EB40; ?EtwGetExtendedSystemHeaderSize@@YAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwGetExtendedSystemHeaderSize(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EB40U)));
    return target(p0);
}

// RVA 0x1EC40; ?EtwpRemovePlaybackEngineBufferReference@@YAJPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRemovePlaybackEngineBufferReference(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EC40U)));
    return target(p0, p1);
}

// RVA 0x1EF90; ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChangeLight(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EF90U)));
    return target(p0, p1, p2);
}

// RVA 0x1FAF4; ?EtwpFreeRtBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeRtBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FAF4U)));
    target(p0, p1);
}

// RVA 0x1FC9C; ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetDispatchEntry(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FC9CU)));
    return target(p0, p1);
}

// RVA 0x213C8; ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x213C8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x21F54; ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustSidState(void* p0, std::int32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F54U)));
    return target(p0, p1, p2);
}

// RVA 0x22F14; ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChange(void* p0, std::int32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22F14U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2346C; ?ScGetClientProcessIdentifier@@YAKPEAUSC_HANDLE__@@PEAT_USERVICE_NOTIFY_CLIENT_IDENTIFIERS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetClientProcessIdentifier(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2346CU)));
    return target(p0, p1, p2);
}

// RVA 0x236F0; ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x236F0U)));
    target(p0, p1);
}

// RVA 0x23C78; ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpLookupNextBufferIndex(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23C78U)));
    return target(p0);
}

// RVA 0x241E4; ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustServiceMainThreadPriority(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x241E4U)));
    return target(p0);
}

// RVA 0x24300; ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateFilterDescriptors(std::uint8_t p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint8_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24300U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x24D6C; ?EtwpCleanupRealTimeState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupRealTimeState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24D6CU)));
    target(p0);
}

// RVA 0x2591C; ?ScNotifyNdr@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyNdr() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2591CU)));
    return target();
}

// RVA 0x259B0; ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z; PDB internal.
inline void global_ScNotifyServiceStatusChangeApc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x259B0U)));
    target(p0, p1, p2);
}

// RVA 0x25B14; ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpSysConfigRundown(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25B14U)));
    return target(p0, p1);
}

// RVA 0x25F00; ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScReadServiceAliasFromRegistry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25F00U)));
    return target(p0, p1, p2);
}

// RVA 0x262C4; ??$guid_to_string_upper@G@tlx@@YAXPEAGAEBU_GUID@@_N@Z; PDB internal.
inline void tlx_guid_to_string_upper_unsigned_short(void* self, void* p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x262C4U)));
    target(self, p0, p1, p2);
}

// RVA 0x26804; ?IsBufferFromBufferCacheSpace@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_IsBufferFromBufferCacheSpace(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26804U)));
    return target(p0, p1);
}

// RVA 0x26844; ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCopyTriggerInfo(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26844U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x28560; ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadA(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28560U)));
    return target(p0);
}

// RVA 0x28560; ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadW(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28560U)));
    return target(p0);
}

// RVA 0x289B8; ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCloseServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x289B8U)));
    return target(p0);
}

// RVA 0x28A04; ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpDecompressStreamBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28A04U)));
    return target(p0);
}

// RVA 0x28B10; ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z; PDB internal.
inline void global_EtwpDefaultEventCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28B10U)));
    target(p0);
}

// RVA 0x290B4; ?EtwpQueryRealTimeTraceProperties@@YAKPEAGPEAU_REALTIME_TRACE_PROPERTIES@@PEAK2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryRealTimeTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x290B4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x29264; ?EtwpDecompressBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEAEK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBuffer(void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29264U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x29634; ?_FreeBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__95200ec8f55c53e3(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29634U)));
    target(self);
}

// RVA 0x29634; ?_FreeBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6f5cac9872eab98c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29634U)));
    target(self);
}

// RVA 0x29D38; ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScConvertToUnicode(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29D38U)));
    return target(p0, p1);
}

// RVA 0x2A0CC; ?EtwpDoBufferCallback2@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback2(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A0CCU)));
    return target(p0, p1);
}

// RVA 0x2A3A4; ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_ETL_VER_LESS_THAN_1_3(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A3A4U)));
    return target(p0);
}

// RVA 0x2A928; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A928U)));
    target(p0);
}

// RVA 0x2A928; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A928U)));
    target(p0);
}

// RVA 0x2C274; ?MemoryFree@@YAXPEAX@Z; PDB internal.
inline void global_MemoryFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C274U)));
    target(p0);
}

// RVA 0x2DE30; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DE30U)));
    return target();
}

// RVA 0x47FB0; ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsA(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FB0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x47FE0; ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsW(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FE0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x48074; ?OpenSCManagerLegacy@@YAKPEBG0KHPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_OpenSCManagerLegacy(const void* p0, const void* p1, std::uint32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(const void*, const void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48074U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4AA80; ?ScCompareServiceTags@@YAHPEAXPEBX1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScCompareServiceTags(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA80U)));
    return target(p0, p1, p2);
}

// RVA 0x4AAA8; ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableA(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AAA8U)));
    return target(p0, p1);
}

// RVA 0x4AC84; ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetServiceTagsReferencingModule(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AC84U)));
    return target(p0, p1, p2);
}

// RVA 0x4ADA8; ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScLowerThreadPriorityAndResume(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ADA8U)));
    return target(p0, p1);
}

// RVA 0x4B240; ?ScClientBindToServerLegacy@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerLegacy(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B240U)));
    return target(p0, p1);
}

// RVA 0x4B340; ?ScClientBindToServerUsingNamedPipes@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingNamedPipes(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B340U)));
    return target(p0, p1);
}

// RVA 0x4B3DC; ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingTCP(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B3DCU)));
    return target(p0, p1);
}

// RVA 0x4B5D0; ?ScClientCanonicalizeServerName@@YAKPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientCanonicalizeServerName(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B5D0U)));
    return target(p0, p1);
}

// RVA 0x4B7C0; ?ScClientInitLegacyBindTlsSlot@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientInitLegacyBindTlsSlot() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7C0U)));
    return target();
}

// RVA 0x4B848; ?ScClientMarkServerAsNeedingNamedPipeFallback@@YAXPEAXH@Z; PDB internal.
inline void global_ScClientMarkServerAsNeedingNamedPipeFallback(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B848U)));
    target(p0, p1);
}

// RVA 0x4B9A0; ?ScClientRetrieveTCPConnectTimeoutOnceCallback@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientRetrieveTCPConnectTimeoutOnceCallback(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B9A0U)));
    return target(p0, p1, p2);
}

// RVA 0x4BA74; ?ScLookupServerName@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScLookupServerName(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA74U)));
    return target(p0);
}

// RVA 0x4BC64; ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z; PDB internal.
inline void global_ScAddCreatedDeletedServiceNames(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC64U)));
    target(p0, p1, p2);
}

// RVA 0x4BDD8; ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScAddRemoveCallbackPendingBlock(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BDD8U)));
    return target(p0, p1, p2);
}

// RVA 0x4BED0; ?ScApcNotifyCallback@@YAXPEAX00@Z; PDB internal.
inline void global_ScApcNotifyCallback(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BED0U)));
    target(p0, p1, p2);
}

// RVA 0x4BF7C; ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScCleanupNotifyList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BF7CU)));
    target(p0);
}

// RVA 0x4C02C; ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z; PDB internal.
inline void global_ScCommonNotifyCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C02CU)));
    target(p0);
}

// RVA 0x4C24C; ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyList(void* p0, void* p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C24CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4C4F4; ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyResults(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4F4U)));
    return target(p0, p1, p2);
}

// RVA 0x4C690; ?ScGetNotifyThread@@YAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C690U)));
    return target(p0);
}

// RVA 0x4C7B0; ?ScInitializeNotify@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitializeNotify() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7B0U)));
    return target();
}

// RVA 0x4C828; ?ScIsCallbackPending@@YAHPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScIsCallbackPending(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C828U)));
    return target(p0);
}

// RVA 0x4C9DC; ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScNotifyThreadCallback(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9DCU)));
    target(p0, p1);
}

// RVA 0x4CBC8; ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z; PDB internal.
inline void global_ScRundownNotifyList(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CBC8U)));
    target(p0, p1);
}

// RVA 0x4D340; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D340U)));
    target(p0);
}

// RVA 0x4D370; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D370U)));
    target(p0);
}

// RVA 0x4D3A0; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D3A0U)));
    target(p0, p1, p2);
}

// RVA 0x4D410; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D410U)));
    target(p0, p1, p2);
}

// RVA 0x4D478; ??$_FindFirst@U_FindFirstFind@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@PEBUETW_BUFFER_HEADER@@@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEBA?AU_FindFirstFind@01@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__69ef23468e63f357(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D478U)));
    return target(self, p0);
}

// RVA 0x4D5CC; ??$_PushBackOne2@AEBQEBU_WMI_BUFFER_HEADER@@@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAA_NAEBQEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline bool vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_3fed74b8da04bb7b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D5CCU)));
    return target(self, p0);
}

// RVA 0x4D67C; ??$_TryEmplace@AEBQEBUETW_BUFFER_HEADER@@AEA_KH@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@IEAA?AU?$pair@V?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@utl@@_N@1@AEBQEBUETW_BUFFER_HEADER@@AEA_K$$QEAH@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__c728888656887dc4(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D67CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D8C4; ??$find@X@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@1@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__8be3d2d4786e0fc1(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8C4U)));
    return target(self, p0);
}

// RVA 0x4D910; ??$string_to_guid@PEAG@tlx@@YAPEAGPEAU_GUID@@AEBQEAG@Z; PDB internal.
[[nodiscard]] inline void* tlx_string_to_guid_unsigned_short(void* self, void* p0, const void* p1) {
    using Fn = void* (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D910U)));
    return target(self, p0, p1);
}

// RVA 0x4E818; ?EtwpCopyLogfileInfoFromOptions@@YAKPEAU_TRACELOG_CONTEXT@@PEBUETW_OPEN_TRACE_OPTIONS@@PEBG2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfoFromOptions(void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E818U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x4E988; ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCallbackRoutine(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E988U)));
    return target(p0);
}

// RVA 0x4EA04; ?EtwpIsXboxGameCore@@YAEXZ; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsXboxGameCore() {
    using Fn = std::uint8_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA04U)));
    return target();
}

// RVA 0x4EAE4; ?EtwpProcessHeaderBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessHeaderBuffer(void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EAE4U)));
    return target(p0, p1);
}

// RVA 0x50868; ?_FindInsertPos@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AU_InsertPosResult@12@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__7833b5514cd566ae(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50868U)));
    return target(self, p0);
}

// RVA 0x50BCC; ?_InitBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ad66c45285ac5d2b(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50BCCU)));
    target(self);
}

// RVA 0x50C14; ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_486ea0db29f02bd8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C14U)));
    target(self);
}

// RVA 0x50C58; ?_InsertAt@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@AEBU_InsertPosResult@12@PEAU?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ee75a8142327e56a(void* self, const void* p0, const void* p1) {
    using Fn = const void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C58U)));
    return target(self, p0, p1);
}

// RVA 0x50D0C; ?_Rehash@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__4bb7a95d53043ac3(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D0CU)));
    return target(self, p0);
}

// RVA 0x50E18; ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_8e95d39c8dc869c2(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50E18U)));
    return target(self, p0);
}

// RVA 0x51044; ?erase@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@V?$_DlistConstIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__e3f08e74a089f015(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51044U)));
    return target(self, p0);
}

// RVA 0x510E0; ?hex_to_u4@tlx@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t tlx_hex_to_u4(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510E0U)));
    return target(self, p0);
}

// RVA 0x52C24; ?EtwpIsPathExpandableA@@YAEPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableA(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C24U)));
    return target(p0);
}

// RVA 0x53BDC; ?EtwpAdvanceToNextBufferInBufferStream@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBufferInBufferStream(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BDCU)));
    return target(p0);
}

// RVA 0x53D3C; ?EtwpCleanupBufferStreamState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupBufferStreamState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D3CU)));
    target(p0);
}

// RVA 0x53F88; ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateHeaderEventForRealtime(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F88U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x540F8; ?EtwpGenerateLogHeaderForRealtime@@YAKPEAU_EVENT_TRACE_PROPERTIES@@KPEAU_TRACE_LOGFILE_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateLogHeaderForRealtime(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x540F8U)));
    return target(p0, p1, p2);
}

// RVA 0x542B4; ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpGetTimeZoneInformation(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542B4U)));
    return target(p0);
}

// RVA 0x5475C; ?EtwpQueryMaximumProcessors@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryMaximumProcessors() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5475CU)));
    return target();
}

// RVA 0x547B4; ?EtwpRealTimeDisconnect@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpRealTimeDisconnect(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x547B4U)));
    target(p0);
}

// RVA 0x54804; ?Pop@ETWP_BUFFER_QUEUE@@QEAAPEBU_WMI_BUFFER_HEADER@@XZ; PDB internal.
[[nodiscard]] inline const void* ETWP_BUFFER_QUEUE_Pop(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54804U)));
    return target(self);
}

// RVA 0x54894; ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z; PDB internal.
inline void global_EtwpAddSystemExtendedItems(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54894U)));
    target(p0, p1, p2, p3);
}

// RVA 0x54988; ?EtwpGetFreeBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetFreeBuffer(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54988U)));
    return target(p0);
}

// RVA 0x549C8; ?EtwpGuidToGroup@@YAEPEBU_GUID@@PEAE@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGuidToGroup(const void* p0, void* p1) {
    using Fn = std::uint8_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x549C8U)));
    return target(p0, p1);
}

// RVA 0x54A0C; ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupCompression(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A0CU)));
    target(p0);
}

// RVA 0x54A68; ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpInitializeCompression(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A68U)));
    return target(p0);
}

// RVA 0x54AFC; ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpIncrementLoggerFile(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54AFCU)));
    return target(p0, p1, p2);
}

// RVA 0x54B78; ?EtwpRealtimeTransition@@YAKPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpRealtimeTransition(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B78U)));
    return target(p0);
}

// RVA 0x54BE4; ?EtwpChangePrivs@@YAKEPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpChangePrivs(std::uint8_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54BE4U)));
    return target(p0, p1);
}

// RVA 0x54D3C; ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGuidToString(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void* (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54D3CU)));
    return target(p0, p1, p2);
}

// RVA 0x54DF0; ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetOrAddAce(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, std::uint8_t p4) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54DF0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5506C; ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetWmiGuidSecurity(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5506CU)));
    return target(p0, p1, p2);
}

// RVA 0x553FC; ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTableCompressedBufferingMode(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x553FCU)));
    return target(p0);
}

// RVA 0x5BB60; ??$GetPtrAs@D@?$SP@EV?$SP_MEM@E@@@@QEBAPEADXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@E@?$SP@EV?$SP_HLOCAL@E@@@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_HLOCAL_unsigned_char____GetPtrAs_unsigned_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@E@?$SP@EV?$SP_MEM@E@@@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_unsigned_char(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@G@?$SP@EV?$SP_MEM@E@@@@QEBAPEAGXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_unsigned_short(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@K@?$SP@KV?$SP_MEM@K@@@@QEBAPEAKXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_long__class_SP_MEM_unsigned_long____GetPtrAs_unsigned_long(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@PEAG@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEBAPEAPEAGXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_short____class_SP_MEM_unsigned_short______GetPtrAs_unsigned_short(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB60; ??$GetPtrAs@X@?$SP@EV?$SP_MEM@E@@@@QEBAPEAXXZ; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____GetPtrAs_void(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    return target(self);
}

// RVA 0x5BB74; ??4?$SP@EV?$SP_HLOCAL@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_HLOCAL_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB74U)));
    return target(self, p0);
}

// RVA 0x5BBA4; ??4?$SP@EV?$SP_MEM@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BBA4U)));
    return target(self, p0);
}

// RVA 0x5BBA4; ??4?$SP@KV?$SP_MEM@K@@@@QEAAAEAV0@V?$CTypeWrapper@PEAK@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_long__class_SP_MEM_unsigned_long____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BBA4U)));
    return target(self, p0);
}

// RVA 0x5BBA4; ??4?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAAEAV0@V?$CTypeWrapper@PEAPEAG@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_short____class_SP_MEM_unsigned_short______operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BBA4U)));
    return target(self, p0);
}

// RVA 0x5BC10; ?addContents@XmlNode@@UEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC10U)));
    return target(self, p0);
}

// RVA 0x5BC10; ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC10U)));
    return target(self, p0);
}

// RVA 0x5BC10; ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC10U)));
    return target(self);
}

// RVA 0x5BC10; ?getName@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC10U)));
    return target(self);
}

// RVA 0x5BC10; ?getValue@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC10U)));
    return target(self);
}

// RVA 0x5BC5C; ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ; PDB internal.
inline void SH_void____class_SH_HANDLE__Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC5CU)));
    target(self);
}

// RVA 0x5BC90; ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC90U)));
    target(self);
}

// RVA 0x5BCC4; ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCC4U)));
    target(self);
}

// RVA 0x5BCC4; ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short__class_SP_MEM_unsigned_short____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCC4U)));
    target(self);
}

// RVA 0x5BCC4; ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCC4U)));
    target(self);
}

// RVA 0x5BCC4; ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCC4U)));
    target(self);
}

// RVA 0x5C244; ?ParseIsolationManifest@@YAJPEBU_UNICODE_STRING@@PEAVIsolationConfig@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationManifest(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C244U)));
    return target(p0, p1, p2);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationMo_a35547056b86afd6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationMod_6ee8036e7e2dbe6d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIAsyncAction@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncAction__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IAsyncInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Private__IComponentStatics2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtend_ad99bf85fa561ab2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@UIVectorStatics@Detail@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__08dba93bcfb7c8ae(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_47c326a19b853acb(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_c61ec637b3b00bad(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C63C; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_bc2105b915329d92(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self);
}

// RVA 0x5C864; ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigCapabilityElement(void* p0, bool p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C864U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5CCC8; ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigConsumesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CCC8U)));
    return target(p0, p1);
}

// RVA 0x5CF80; ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF80U)));
    return target(p0, p1);
}

// RVA 0x5D978; ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerGroupElement(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D978U)));
    return target(p0, p1, p2);
}

// RVA 0x5E29C; ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigIsolationElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E29CU)));
    return target(p0, p1);
}

// RVA 0x5E69C; ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigMitigationsElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E69CU)));
    return target(p0, p1);
}

// RVA 0x5E894; ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigOptionElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E894U)));
    return target(p0, p1);
}

// RVA 0x5F6FC; ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* IsolationContainer_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F6FCU)));
    return target(self, p0);
}

// RVA 0x60528; ?GetPackageCapabilitySid@IsolationContainer@@AEBA_NPEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool IsolationContainer_GetPackageCapabilitySid(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60528U)));
    return target(self, p0);
}

// RVA 0x6106C; ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z; PDB internal.
inline void IsolationConfig_FreeSidArray(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6106CU)));
    target(p0, p1);
}

// RVA 0x62C78; ?IsAllAppPackagesSid@Capability@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool Capability_IsAllAppPackagesSid(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C78U)));
    return target(self);
}

// RVA 0x63318; ??$CreateExternalVector@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@detail@Internal@Collections@Foundation@Windows@@YAJP8IVectorStatics@Detail@234@EAAJPEAPEAU?$IVector@PEAUHSTRING__@@@234@@ZPEAPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@1234@@Z; PDB internal.
[[nodiscard]] inline std::int32_t detail_CreateExternalVector_struct_HSTRING_____class_Windows__Foundation__Colle_8185467752c3522e(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63318U)));
    return target(self, p0, p1);
}

// RVA 0x6344C; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__625fd28b970fecc6(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6344CU)));
    return target(self, p0);
}

// RVA 0x63598; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__43a7de4a1a415c4a(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63598U)));
    return target(self, p0);
}

// RVA 0x636E4; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__7ab71f4989ed18e8(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636E4U)));
    return target(self, p0);
}

// RVA 0x64008; ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t HStringReference_AddOne(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64008U)));
    return target(p0);
}

// RVA 0x64030; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_38f926c7aac73cf3(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64030U)));
    return target(self);
}

// RVA 0x64030; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_545e999466769551(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64030U)));
    return target(self);
}

// RVA 0x64030; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3edcef847cfff58b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64030U)));
    return target(self);
}

// RVA 0x64050; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64050U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6409C; ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6409CU)));
    return target(p0);
}

// RVA 0x64160; ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAcProcess(void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64160U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x64304; ?CreateIsolatedProcessInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessInternal(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64304U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x644BC; ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x644BCU)));
    return target(p0, p1);
}

// RVA 0x645D8; ?CreateIsolationContainerInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolationContainerInternal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645D8U)));
    return target(p0, p1);
}

// RVA 0x64680; ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateNormalProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64680U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x64764; ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRac(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64764U)));
    return target(p0, p1);
}

// RVA 0x64B18; ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRacProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B18U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x64D4C; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D4CU)));
    target(self, p0, p1, p2);
}

// RVA 0x64D90; ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateUiRacProcess(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D90U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x650D0; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650D0U)));
    return target(self, p0);
}

// RVA 0x650F4; ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateStringCapabilityVector(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650F4U)));
    return target(p0, p1);
}

// RVA 0x651F0; ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_STARTUPINFOEXW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateThreadProcAttributeList(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651F0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x654A4; ?GetManifestProperties@@YAXPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@@Z; PDB internal.
inline void global_GetManifestProperties(const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x654A4U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x65560; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65560U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x655C0; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655C0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x6561C; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6561CU)));
    return target(p0, p1);
}

// RVA 0x65678; ?LogIfFailedMaxAttempts@@YAXKKJPEBG@Z; PDB internal.
inline void global_LogIfFailedMaxAttempts(std::uint32_t p0, std::uint32_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65678U)));
    target(p0, p1, p2, p3);
}

// RVA 0x656A0; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x656A0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x65700; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_fa1419795a63b0d0(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65700U)));
    return target(self, p0, p1);
}

// RVA 0x657A0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ab1de9b8d543314a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657A0U)));
    return target(self, p0, p1);
}

// RVA 0x65840; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_71c5e446dfd094f8(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65840U)));
    return target(self, p0, p1);
}

// RVA 0x658E0; ?RaiseException@Details@WRL@Microsoft@@YAXJK@Z; PDB internal.
inline void Details_RaiseException(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x658E0U)));
    target(self, p0, p1);
}

// RVA 0x65900; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_699a08daf6e74ed4(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65900U)));
    return target(self);
}

// RVA 0x65900; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_d62c5d7b3e08bce6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65900U)));
    return target(self);
}

// RVA 0x65900; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ac5227fe2a1da7ec(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65900U)));
    return target(self);
}

// RVA 0x65970; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65970U)));
    return target(self, p0);
}

// RVA 0x65994; ?RestrictTokenIfElevated@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RestrictTokenIfElevated(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65994U)));
    return target(p0, p1);
}

// RVA 0x65B78; ?RunningInAppContainer@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_RunningInAppContainer() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B78U)));
    return target();
}

// RVA 0x65BD4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65BD4U)));
    return target(self, p0);
}

// RVA 0x65C00; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C00U)));
    return target(self, p0);
}

// RVA 0x65C30; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65FF0; ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAcProcessCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65FF0U)));
    target(p0);
}

// RVA 0x6605C; ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAppContainerCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6605CU)));
    target(p0);
}

// RVA 0x660C8; ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogAttributeListGenerationError(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x660C8U)));
    target(p0, p1);
}

// RVA 0x66140; ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z; PDB internal.
inline void TelemetryHelper_LogContainerNotFoundError(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66140U)));
    target(p0);
}

// RVA 0x661AC; ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolatedProcessSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x661ACU)));
    target();
}

// RVA 0x6620C; ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6620CU)));
    target();
}

// RVA 0x6626C; ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogCreateNormalProcessError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6626CU)));
    target(p0);
}

// RVA 0x662D8; ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogDeleteContainerError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x662D8U)));
    target(p0);
}

// RVA 0x66344; ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogDeleteIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66344U)));
    target();
}

// RVA 0x663A4; ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogIsolatedProcessTokenCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663A4U)));
    target(p0, p1);
}

// RVA 0x6641C; ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6641CU)));
    target(p0, p1);
}

// RVA 0x66494; ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRestrictedAppContainerCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66494U)));
    target(p0, p1);
}

// RVA 0x6650C; ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogUiRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6650CU)));
    target(p0, p1);
}

// RVA 0x66584; ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogUnknownParsingError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66584U)));
    target(p0);
}

// RVA 0x666D8; ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z; PDB internal.
inline void global_ScFreeTriggerInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x666D8U)));
    target(p0);
}

// RVA 0x6696C; ?ScMapRpcError@@YAKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScMapRpcError(std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6696CU)));
    return target(p0, p1);
}

// RVA 0x68648; ?IsTextChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTextChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68648U)));
    return target(p0);
}

// RVA 0x68688; ?IsValidChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68688U)));
    return target(p0);
}

// RVA 0x686CC; ?IsValidFirstIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidFirstIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x686CCU)));
    return target(p0);
}

// RVA 0x686F8; ?IsValidIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x686F8U)));
    return target(p0);
}

// RVA 0x6873C; ?IsWhitespace@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWhitespace(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6873CU)));
    return target(p0);
}

// RVA 0x68764; ?abandonCur@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_abandonCur(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68764U)));
    target(self);
}

// RVA 0x687A8; ?construct@XmlInputBuffer@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x687A8U)));
    return target();
}

// RVA 0x68834; ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_construct(void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68834U)));
    return target(p0, p1, p2);
}

// RVA 0x6892C; ?eat@XmlInputBuffer@@QEAAXK@Z; PDB internal.
inline void XmlInputBuffer_eat(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6892CU)));
    target(self, p0);
}

// RVA 0x68970; ?eatString@XmlInputBuffer@@QEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_eatString(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68970U)));
    return target(self);
}

// RVA 0x68A14; ?eatWhitespace@XmlInputBuffer@@QEAAXXZ; PDB internal.
inline void XmlInputBuffer_eatWhitespace(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A14U)));
    target(self);
}

// RVA 0x68AAC; ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68AACU)));
    return target(p0, p1);
}

// RVA 0x69014; ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69014U)));
    return target(p0, p1);
}

// RVA 0x69218; ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69218U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x69438; ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69438U)));
    return target(p0, p1);
}

// RVA 0x69830; ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69830U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x69F18; ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69F18U)));
    return target(p0, p1);
}

// RVA 0x6A0C0; ?popMode@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_popMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A0C0U)));
    target(self);
}

// RVA 0x6A138; ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlInputBuffer_postBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A138U)));
    return target(self, p0, p1);
}

// RVA 0x6A278; ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlStreamProcessor_processBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A278U)));
    return target(self, p0, p1);
}

// RVA 0x6A460; ?reportError@XmlParserState@@QEAAXPEBG@Z; PDB internal.
inline void XmlParserState_reportError(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A460U)));
    target(self, p0);
}

// RVA 0x6A480; ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_retrieveDocument(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A480U)));
    return target(self);
}

// RVA 0x6A518; ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z; PDB internal.
inline void XmlParserState_setCur(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A518U)));
    target(self, p0);
}

// RVA 0x6AA50; ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA50U)));
    return target(self, p0);
}

// RVA 0x6AA60; ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA60U)));
    return target(self, p0);
}

// RVA 0x6AA70; ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA70U)));
    return target(self, p0);
}

// RVA 0x6AB80; ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB80U)));
    return target(self, p0);
}

// RVA 0x6ABE4; ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ABE4U)));
    return target(self, p0);
}

// RVA 0x6AC5C; ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNodeSet(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC5CU)));
    return target(self, p0);
}

// RVA 0x6AD00; ?append@XmlListNode@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlListNode_append(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD00U)));
    return target(self, p0);
}

// RVA 0x6AD20; ?construct@XmlDocument@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD20U)));
    return target();
}

// RVA 0x6ADA8; ?construct@XmlTagPair@@SAPEAV1@PEAG@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_construct(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADA8U)));
    return target(p0);
}

// RVA 0x6AE40; ?deleteList@XmlListNode@@QEAAXXZ; PDB internal.
inline void XmlListNode_deleteList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE40U)));
    target(self);
}

// RVA 0x6AE90; ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE90U)));
    return target(self);
}

// RVA 0x6AE90; ?getName@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE90U)));
    return target(self);
}

// RVA 0x6AE90; ?getName@XmlProcInst@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlProcInst_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE90U)));
    return target(self);
}

// RVA 0x6AE90; ?getName@XmlTagPair@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlTagPair_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE90U)));
    return target(self);
}

// RVA 0x6AEA0; ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AEA0U)));
    return target(self);
}

// RVA 0x6AEA0; ?getValue@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AEA0U)));
    return target(self);
}

// RVA 0x6AEB0; ?getParent@XmlNode@@UEAAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getParent(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AEB0U)));
    return target(self);
}

// RVA 0x6AF20; ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorNext(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF20U)));
    return target(self, p0);
}

// RVA 0x6AF4C; ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorReset(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF4CU)));
    return target(self, p0);
}

// RVA 0x6AF70; ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF70U)));
    return target(self, p0);
}

// RVA 0x6B000; ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B000U)));
    return target(self, p0);
}

// RVA 0x6B070; ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B070U)));
    return target(self, p0);
}

// RVA 0x6B0D0; ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B0D0U)));
    return target(self, p0);
}

// RVA 0x6B160; ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B160U)));
    return target(self, p0);
}

// RVA 0x6B2D0; ?output@XmlText@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B2D0U)));
    return target(self, p0);
}

// RVA 0x6B2F0; ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlAttr_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B2F0U)));
    return target(self);
}

// RVA 0x6B3A0; ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlComment_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B3A0U)));
    return target(self);
}

// RVA 0x6B410; ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B410U)));
    return target(self);
}

// RVA 0x6B420; ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlProcInst_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B420U)));
    return target(self);
}

// RVA 0x6B4D0; ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B4D0U)));
    return target(self);
}

// RVA 0x6B520; ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlText_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B520U)));
    return target(self);
}

// RVA 0x6B590; ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlAttr_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B590U)));
    return target(self, p0);
}

// RVA 0x6B670; ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlComment_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B670U)));
    return target(self, p0);
}

// RVA 0x6B700; ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlDocument_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B700U)));
    return target(self, p0);
}

// RVA 0x6B794; ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B794U)));
    return target(self, p0);
}

// RVA 0x6B890; ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlProcInst_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B890U)));
    return target(self, p0);
}

// RVA 0x6B970; ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B970U)));
    return target(self, p0);
}

// RVA 0x6BA80; ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlText_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BA80U)));
    return target(self, p0);
}

// RVA 0x6BB10; ?release@ObjBase@@UEAAXXZ; PDB internal.
inline void ObjBase_release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BB10U)));
    target(self);
}

} // namespace windissect_calls

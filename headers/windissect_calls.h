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
if (live_timestamp != 793664106U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "921097b7638bcdf3a1634b426dfce92df835a25e6c4076ccc63bd44c26561317"; }

// RVA 0x2314; ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetLastBufferWithMarker(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2314U)));
    return target(p0);
}

// RVA 0x242C; ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetupRealTimeContext(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x242CU)));
    return target(p0);
}

// RVA 0x2AFC; ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpCleanupStreamList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AFCU)));
    target(p0);
}

// RVA 0x2BC4; ?_Uninit@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAAXXZ; PDB internal.
inline void vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_769d83d8e24c9cf9(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BC4U)));
    target(self);
}

// RVA 0x2BF0; ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCalculateMaxStreams(std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BF0U)));
    return target(p0, p1);
}

// RVA 0x3100; ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAddFileStream(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3100U)));
    return target(p0, p1);
}

// RVA 0x3370; ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpHeapCreate(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3370U)));
    return target(p0);
}

// RVA 0x339C; ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x339CU)));
    target(p0, p1);
}

// RVA 0x33F4; ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
inline void global_EtwpCleanupTraceLog(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F4U)));
    target(p0, p1);
}

// RVA 0x3DCC; ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapPop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DCCU)));
    target(p0);
}

// RVA 0x4F40; ?EtwpAdvanceToNextBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F40U)));
    return target(p0);
}

// RVA 0x5410; ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapResortFromTop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5410U)));
    target(p0);
}

// RVA 0x57F0; ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpHeapPush(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57F0U)));
    target(p0, p1);
}

// RVA 0x59AC; ?EtwpFreeRtBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeRtBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59ACU)));
    target(p0, p1);
}

// RVA 0x5AB0; ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpUpdateStreamQpcDelta(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB0U)));
    target(p0);
}

// RVA 0x5B54; ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B54U)));
    return target(p0, p1);
}

// RVA 0x5BC0; ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEventEx(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC0U)));
    return target(p0);
}

// RVA 0x5E40; ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEvent(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E40U)));
    return target(p0);
}

// RVA 0x6660; ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCurrentBuffer(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6660U)));
    return target(p0, p1);
}

// RVA 0x69C4; ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetNextBuffer(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69C4U)));
    return target(p0);
}

// RVA 0x6BF8; ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpUpdateBufferEntryQpcDelta(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BF8U)));
    target(p0, p1);
}

// RVA 0x6C80; ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsQpcDeltaEvent(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C80U)));
    return target(p0);
}

// RVA 0x6CC0; ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBufferInPlace(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC0U)));
    return target(p0, p1);
}

// RVA 0x6D80; ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTable(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D80U)));
    return target(p0);
}

// RVA 0x6FE0; ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetNextEvent(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint8_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FE0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x71BC; ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpValidateBuffer(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71BCU)));
    return target(p0, p1);
}

// RVA 0x7200; ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpInsertBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7200U)));
    target(p0, p1);
}

// RVA 0x7370; ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetEventSequence(void* p0, void* p1, void* p2) {
    using Fn = std::uint8_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7370U)));
    return target(p0, p1, p2);
}

// RVA 0x73B8; ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessLogHeader(void* p0, std::uint32_t p1, std::uint8_t p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B8U)));
    return target(p0, p1, p2);
}

// RVA 0x7E50; ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventTrace(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E50U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x8830; ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateCurrentTime(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8830U)));
    target(p0, p1, p2);
}

// RVA 0x8970; ?EtwpReadSpecialHeaderEvents@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpReadSpecialHeaderEvents(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8970U)));
    return target(p0, p1, p2);
}

// RVA 0x8E58; ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z; PDB internal.
inline void global_EtwpCopyLogHeader(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E58U)));
    target(p0, p1, p2, p3);
}

// RVA 0x8F1C; ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStartLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F1CU)));
    return target(p0, p1, p2);
}

// RVA 0x9018; ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateLogFileMode(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9018U)));
    return target(p0, p1);
}

// RVA 0x9110; ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpCopyPropertiesToInfo(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9110U)));
    target(p0, p1);
}

// RVA 0x91F0; ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckFlagExtensions(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91F0U)));
    return target(p0, p1);
}

// RVA 0x92D4; ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyFlagExtensions(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92D4U)));
    return target(p0, p1, p2);
}

// RVA 0x9E3C; ?EtwpCacheMaxLogger@@YAXXZ; PDB internal.
inline void global_EtwpCacheMaxLogger() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E3CU)));
    target();
}

// RVA 0xADD0; ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStopLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADD0U)));
    return target(p0, p1, p2);
}

// RVA 0xB100; ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpUpdateLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB100U)));
    return target(p0, p1, p2);
}

// RVA 0xB17C; ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpFlushLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB17CU)));
    return target(p0, p1, p2);
}

// RVA 0xB430; ?EtwpQueryAllTraces@@YAKPEAPEAU_EVENT_TRACE_PROPERTIES@@KPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryAllTraces(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB430U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xC2A8; ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2A8U)));
    return target(p0, p1, p2);
}

// RVA 0xC57C; ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpFixupLoggerStrings(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC57CU)));
    target(p0);
}

// RVA 0xC5D4; ?EtwpIsPathExpandableW@@YAEPEBG@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableW(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5D4U)));
    return target(p0);
}

// RVA 0xC7F0; ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckForEnoughFreeSpace(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC7F0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xCAB4; ?EtwpRegOpenKey@@YAJPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRegOpenKey(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCAB4U)));
    return target(p0, p1);
}

// RVA 0xD470; ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScProcessServiceHandleClose(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD470U)));
    return target(p0, p1);
}

// RVA 0xDDF0; ?ScClientBindToLocalMachineUsingAlpc@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToLocalMachineUsingAlpc(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDDF0U)));
    return target(p0);
}

// RVA 0xEA90; ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableW(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEA90U)));
    return target(p0, p1);
}

// RVA 0xEC20; ?ScCheckServiceSids@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCheckServiceSids() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC20U)));
    return target();
}

// RVA 0xEEC0; ?ScDispatcherLoop@@YAXPEAPEAX@Z; PDB internal.
inline void global_ScDispatcherLoop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEEC0U)));
    target(p0);
}

// RVA 0xFB28; ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetDispatchEntry(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFB28U)));
    return target(p0, p1);
}

// RVA 0xFBC4; ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScReadServiceAliasFromRegistry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFBC4U)));
    return target(p0, p1, p2);
}

// RVA 0xFD70; ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCloseServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFD70U)));
    return target(p0);
}

// RVA 0xFFDC; ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustSidState(void* p0, std::int32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFFDCU)));
    return target(p0, p1, p2);
}

// RVA 0x167A0; ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventRecord(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x167A0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x19380; ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z; PDB internal.
inline void global_EtwpDoEventCallbacks(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19380U)));
    target(p0, p1);
}

// RVA 0x1A384; ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScQueryServiceConfigEx(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A384U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x1DF70; ?EtwGetExtendedSystemHeaderSize@@YAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwGetExtendedSystemHeaderSize(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DF70U)));
    return target(p0);
}

// RVA 0x1DFF4; ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChangeLight(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DFF4U)));
    return target(p0, p1, p2);
}

// RVA 0x1E740; ?EtwpRemovePlaybackEngineBufferReference@@YAJPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpRemovePlaybackEngineBufferReference(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E740U)));
    return target(p0, p1);
}

// RVA 0x20670; ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20670U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x21618; ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpFreeTraceContextWithLock(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21618U)));
    target(p0);
}

// RVA 0x217B0; ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChange(void* p0, std::int32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x217B0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x22CB0; ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpLookupNextBufferIndex(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22CB0U)));
    return target(p0);
}

// RVA 0x22F7C; ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z; PDB internal.
inline void global_EtwpCopyInfoToProperties(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22F7CU)));
    target(p0, p1);
}

// RVA 0x23030; ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustServiceMainThreadPriority(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23030U)));
    return target(p0);
}

// RVA 0x23D14; ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateFilterDescriptors(std::uint8_t p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint8_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23D14U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x24970; ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfo(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24970U)));
    return target(p0, p1);
}

// RVA 0x24B00; ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z; PDB internal.
inline void global_ScNotifyServiceStatusChangeApc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24B00U)));
    target(p0, p1, p2);
}

// RVA 0x24DC0; ?EtwpCleanupRealTimeState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupRealTimeState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24DC0U)));
    target(p0);
}

// RVA 0x2532C; ?ScNotifyNdr@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyNdr() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2532CU)));
    return target();
}

// RVA 0x25578; ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6ff6b228e1326320(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25578U)));
    target(self);
}

// RVA 0x25C30; ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpAllocateTraceHandle(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25C30U)));
    return target(p0);
}

// RVA 0x25D58; ?IsBufferFromBufferCacheSpace@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_IsBufferFromBufferCacheSpace(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25D58U)));
    return target(p0, p1);
}

// RVA 0x27660; ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadA(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27660U)));
    return target(p0);
}

// RVA 0x27660; ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadW(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27660U)));
    return target(p0);
}

// RVA 0x279F0; ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpDecompressStreamBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x279F0U)));
    return target(p0);
}

// RVA 0x28094; ?EtwpQueryRealTimeTraceProperties@@YAKPEAGPEAU_REALTIME_TRACE_PROPERTIES@@PEAK2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryRealTimeTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28094U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x28460; ??$guid_to_string_upper@G@tlx@@YAXPEAGAEBU_GUID@@_N@Z; PDB internal.
inline void tlx_guid_to_string_upper_unsigned_short(void* self, void* p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28460U)));
    target(self, p0, p1, p2);
}

// RVA 0x28CE0; ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScConvertToUnicode(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28CE0U)));
    return target(p0, p1);
}

// RVA 0x28F6C; ?EtwpDoBufferCallback2@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback2(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28F6CU)));
    return target(p0, p1);
}

// RVA 0x290E0; ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScOpenServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x290E0U)));
    return target(p0);
}

// RVA 0x291C4; ?EtwpDeliverDebugInfoEvents@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpDeliverDebugInfoEvents(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x291C4U)));
    target(p0, p1);
}

// RVA 0x29254; ?_FreeBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__95200ec8f55c53e3(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29254U)));
    target(self);
}

// RVA 0x29254; ?_FreeBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6f5cac9872eab98c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29254U)));
    target(self);
}

// RVA 0x2932C; ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateTimeMultipler(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2932CU)));
    target(p0);
}

// RVA 0x29498; ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_ETL_VER_LESS_THAN_1_3(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29498U)));
    return target(p0);
}

// RVA 0x29A28; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29A28U)));
    target(p0);
}

// RVA 0x29A28; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29A28U)));
    target(p0);
}

// RVA 0x2B0D0; ?MemoryFree@@YAXPEAX@Z; PDB internal.
inline void global_MemoryFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B0D0U)));
    target(p0);
}

// RVA 0x2C980; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C980U)));
    return target();
}

// RVA 0x488C0; ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsA(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x488C0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x488F0; ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsW(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x488F0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x48984; ?OpenSCManagerLegacy@@YAKPEBG0KHPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_OpenSCManagerLegacy(const void* p0, const void* p1, std::uint32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(const void*, const void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48984U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x48A70; ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCopyTriggerInfo(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A70U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x4B7B0; ?ScCompareServiceTags@@YAHPEAXPEBX1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScCompareServiceTags(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7B0U)));
    return target(p0, p1, p2);
}

// RVA 0x4B7DC; ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableA(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7DCU)));
    return target(p0, p1);
}

// RVA 0x4B9B0; ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetServiceTagsReferencingModule(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B9B0U)));
    return target(p0, p1, p2);
}

// RVA 0x4BAD4; ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScLowerThreadPriorityAndResume(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAD4U)));
    return target(p0, p1);
}

// RVA 0x4BFA0; ?ScClientBindToServerLegacy@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerLegacy(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BFA0U)));
    return target(p0, p1);
}

// RVA 0x4C09C; ?ScClientBindToServerUsingNamedPipes@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingNamedPipes(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C09CU)));
    return target(p0, p1);
}

// RVA 0x4C130; ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingTCP(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C130U)));
    return target(p0, p1);
}

// RVA 0x4C324; ?ScClientCanonicalizeServerName@@YAKPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientCanonicalizeServerName(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C324U)));
    return target(p0, p1);
}

// RVA 0x4C510; ?ScClientInitLegacyBindTlsSlot@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientInitLegacyBindTlsSlot() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C510U)));
    return target();
}

// RVA 0x4C598; ?ScClientMarkServerAsNeedingNamedPipeFallback@@YAXPEAXH@Z; PDB internal.
inline void global_ScClientMarkServerAsNeedingNamedPipeFallback(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C598U)));
    target(p0, p1);
}

// RVA 0x4C6F0; ?ScClientRetrieveTCPConnectTimeoutOnceCallback@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientRetrieveTCPConnectTimeoutOnceCallback(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C6F0U)));
    return target(p0, p1, p2);
}

// RVA 0x4C7BC; ?ScLookupServerName@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScLookupServerName(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7BCU)));
    return target(p0);
}

// RVA 0x4C9A0; ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z; PDB internal.
inline void global_ScAddCreatedDeletedServiceNames(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9A0U)));
    target(p0, p1, p2);
}

// RVA 0x4CB1C; ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScAddRemoveCallbackPendingBlock(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB1CU)));
    return target(p0, p1, p2);
}

// RVA 0x4CC10; ?ScApcNotifyCallback@@YAXPEAX00@Z; PDB internal.
inline void global_ScApcNotifyCallback(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC10U)));
    target(p0, p1, p2);
}

// RVA 0x4CCBC; ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScCleanupNotifyList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CCBCU)));
    target(p0);
}

// RVA 0x4CD6C; ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z; PDB internal.
inline void global_ScCommonNotifyCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CD6CU)));
    target(p0);
}

// RVA 0x4CF7C; ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyList(void* p0, void* p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF7CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4D220; ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyResults(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D220U)));
    return target(p0, p1, p2);
}

// RVA 0x4D3C0; ?ScGetNotifyThread@@YAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D3C0U)));
    return target(p0);
}

// RVA 0x4D4D4; ?ScInitializeNotify@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitializeNotify() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D4D4U)));
    return target();
}

// RVA 0x4D54C; ?ScIsCallbackPending@@YAHPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScIsCallbackPending(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D54CU)));
    return target(p0);
}

// RVA 0x4D5A4; ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScNotifyThreadCallback(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D5A4U)));
    target(p0, p1);
}

// RVA 0x4D78C; ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z; PDB internal.
inline void global_ScRundownNotifyList(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D78CU)));
    target(p0, p1);
}

// RVA 0x4DE2C; ??$_FindFirst@U_FindFirstFind@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@PEBUETW_BUFFER_HEADER@@@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEBA?AU_FindFirstFind@01@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__69ef23468e63f357(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE2CU)));
    return target(self, p0);
}

// RVA 0x4DF78; ??$_PushBackOne2@AEBQEBU_WMI_BUFFER_HEADER@@@?$vector@PEBU_WMI_BUFFER_HEADER@@V?$allocator@PEBU_WMI_BUFFER_HEADER@@@utl@@@utl@@AEAA_NAEBQEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline bool vector_struct__WMI_BUFFER_HEADER_const____class_utl__allocator_struct__WMI_BUFF_3fed74b8da04bb7b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF78U)));
    return target(self, p0);
}

// RVA 0x4E028; ??$_TryEmplace@AEBQEBUETW_BUFFER_HEADER@@AEA_KH@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@IEAA?AU?$pair@V?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@utl@@_N@1@AEBQEBUETW_BUFFER_HEADER@@AEA_K$$QEAH@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__c728888656887dc4(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E028U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E280; ??$find@X@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@1@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__8be3d2d4786e0fc1(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E280U)));
    return target(self, p0);
}

// RVA 0x4E2AC; ??$string_to_guid@PEAG@tlx@@YAPEAGPEAU_GUID@@AEBQEAG@Z; PDB internal.
[[nodiscard]] inline void* tlx_string_to_guid_unsigned_short(void* self, void* p0, const void* p1) {
    using Fn = void* (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E2ACU)));
    return target(self, p0, p1);
}

// RVA 0x4EA7C; ?EtwpCopyLogfileInfoFromOptions@@YAKPEAU_TRACELOG_CONTEXT@@PEBUETW_OPEN_TRACE_OPTIONS@@PEBG2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfoFromOptions(void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA7CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x4EBF0; ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z; PDB internal.
inline void global_EtwpDefaultEventCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBF0U)));
    target(p0);
}

// RVA 0x4ECEC; ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCallbackRoutine(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ECECU)));
    return target(p0);
}

// RVA 0x4ED68; ?EtwpIsXboxGameCore@@YAEXZ; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsXboxGameCore() {
    using Fn = std::uint8_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED68U)));
    return target();
}

// RVA 0x4EE44; ?EtwpProcessHeaderBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEBU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessHeaderBuffer(void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EE44U)));
    return target(p0, p1);
}

// RVA 0x4F104; ?_FindInsertPos@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AU_InsertPosResult@12@AEBQEBUETW_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__7833b5514cd566ae(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F104U)));
    return target(self, p0);
}

// RVA 0x4F460; ?_InitBuckets@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ad66c45285ac5d2b(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F460U)));
    target(self);
}

// RVA 0x4F4A0; ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_486ea0db29f02bd8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F4A0U)));
    target(self);
}

// RVA 0x4F4DC; ?_InsertAt@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@AEBU_InsertPosResult@12@PEAU?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__ee75a8142327e56a(void* self, const void* p0, const void* p1) {
    using Fn = const void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F4DCU)));
    return target(self, p0, p1);
}

// RVA 0x4F590; ?_Rehash@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__4bb7a95d53043ac3(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F590U)));
    return target(self, p0);
}

// RVA 0x4F698; ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_8e95d39c8dc869c2(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F698U)));
    return target(self, p0);
}

// RVA 0x4F874; ?erase@?$_HashTable@PEBUETW_BUFFER_HEADER@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@U?$hash@PEBUETW_BUFFER_HEADER@@@3@U?$equal_to@PEBUETW_BUFFER_HEADER@@@3@V?$allocator@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@3@$0A@@utl@@QEAA?AV?$_DlistIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@V?$_DlistConstIt@U?$_HashNode@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@utl@@@utl@@U?$pair@QEBUETW_BUFFER_HEADER@@UPROCESS_TRACE_BUFFER_REF_ENTRY@@@2@@2@@Z; PDB internal.
[[nodiscard]] inline const void* HashTable_struct_ETW_BUFFER_HEADER_const____struct_utl__pair_struct_ETW_BUFFER__e3f08e74a089f015(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F874U)));
    return target(self, p0);
}

// RVA 0x4F914; ?hex_to_u4@tlx@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t tlx_hex_to_u4(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F914U)));
    return target(self, p0);
}

// RVA 0x50EA8; ?EtwpIsPathExpandableA@@YAEPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsPathExpandableA(const void* p0) {
    using Fn = std::uint8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50EA8U)));
    return target(p0);
}

// RVA 0x5288C; ?EtwpAdvanceToNextBufferInBufferStream@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpAdvanceToNextBufferInBufferStream(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5288CU)));
    return target(p0);
}

// RVA 0x529E8; ?EtwpCleanupBufferStreamState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupBufferStreamState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529E8U)));
    target(p0);
}

// RVA 0x52C38; ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateHeaderEventForRealtime(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C38U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x52DA8; ?EtwpGenerateLogHeaderForRealtime@@YAKPEAU_EVENT_TRACE_PROPERTIES@@KPEAU_TRACE_LOGFILE_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateLogHeaderForRealtime(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52DA8U)));
    return target(p0, p1, p2);
}

// RVA 0x52F4C; ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpGetTimeZoneInformation(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52F4CU)));
    return target(p0);
}

// RVA 0x533F0; ?EtwpQueryMaximumProcessors@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryMaximumProcessors() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x533F0U)));
    return target();
}

// RVA 0x53448; ?EtwpRealTimeDisconnect@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpRealTimeDisconnect(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53448U)));
    target(p0);
}

// RVA 0x53498; ?Pop@ETWP_BUFFER_QUEUE@@QEAAPEBU_WMI_BUFFER_HEADER@@XZ; PDB internal.
[[nodiscard]] inline const void* ETWP_BUFFER_QUEUE_Pop(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53498U)));
    return target(self);
}

// RVA 0x53520; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53520U)));
    target(p0);
}

// RVA 0x53550; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53550U)));
    target(p0);
}

// RVA 0x53580; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53580U)));
    target(p0, p1, p2);
}

// RVA 0x535F0; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x535F0U)));
    target(p0, p1, p2);
}

// RVA 0x53D80; ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z; PDB internal.
inline void global_EtwpAddSystemExtendedItems(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D80U)));
    target(p0, p1, p2, p3);
}

// RVA 0x53E48; ?EtwpGetFreeBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetFreeBuffer(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E48U)));
    return target(p0);
}

// RVA 0x53E88; ?EtwpGuidToGroup@@YAEPEBU_GUID@@PEAE@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGuidToGroup(const void* p0, void* p1) {
    using Fn = std::uint8_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E88U)));
    return target(p0, p1);
}

// RVA 0x55E6C; ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupCompression(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E6CU)));
    target(p0);
}

// RVA 0x55EC0; ?EtwpDecompressBuffer@@YAKPEAU_TRACELOG_CONTEXT@@PEAEK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBuffer(void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55EC0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x55F10; ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpInitializeCompression(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F10U)));
    return target(p0);
}

// RVA 0x55F9C; ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpIncrementLoggerFile(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F9CU)));
    return target(p0, p1, p2);
}

// RVA 0x56018; ?EtwpRealtimeTransition@@YAKPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpRealtimeTransition(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56018U)));
    return target(p0);
}

// RVA 0x56084; ?EtwpChangePrivs@@YAKEPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpChangePrivs(std::uint8_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56084U)));
    return target(p0, p1);
}

// RVA 0x561D8; ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGuidToString(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void* (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x561D8U)));
    return target(p0, p1, p2);
}

// RVA 0x5628C; ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetOrAddAce(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, std::uint8_t p4) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5628CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x56508; ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetWmiGuidSecurity(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56508U)));
    return target(p0, p1, p2);
}

// RVA 0x56890; ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpSysConfigRundown(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56890U)));
    return target(p0, p1);
}

// RVA 0x568E4; ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTableCompressedBufferingMode(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x568E4U)));
    return target(p0);
}

// RVA 0x5D320; ??4?$SP@EV?$SP_HLOCAL@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_HLOCAL_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D320U)));
    return target(self, p0);
}

// RVA 0x5D350; ??4?$SP@EV?$SP_MEM@E@@@@QEAAAEAV0@V?$CTypeWrapper@PEAE@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_char__class_SP_MEM_unsigned_char____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D350U)));
    return target(self, p0);
}

// RVA 0x5D350; ??4?$SP@KV?$SP_MEM@K@@@@QEAAAEAV0@V?$CTypeWrapper@PEAK@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_long__class_SP_MEM_unsigned_long____operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D350U)));
    return target(self, p0);
}

// RVA 0x5D350; ??4?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAAEAV0@V?$CTypeWrapper@PEAPEAG@@@Z; PDB internal.
[[nodiscard]] inline void* SP_unsigned_short____class_SP_MEM_unsigned_short______operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D350U)));
    return target(self, p0);
}

// RVA 0x5D380; ?BitBlt@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@HHHH0HHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_BitBlt(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6, std::int32_t p7, std::uint32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x5D380; ?CreateCompatibleBitmap@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@HH@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateCompatibleBitmap(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?CreateCompatibleDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateCompatibleDC(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?CreateDIBSection@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@PEBUtagBITMAPINFO@@IPEAPEAXPEAXK@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateDIBSection(void* self, void* p0, const void* p1, std::uint32_t p2, void* p3, void* p4, std::uint32_t p5) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D380; ?CreateFontIndirectW@WARBIRD_DELAY_LOAD@@YAPEAUHFONT__@@PEBUtagLOGFONTW@@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateFontIndirectW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?CreateSolidBrush@WARBIRD_DELAY_LOAD@@YAPEAUHBRUSH__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateSolidBrush(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?DeleteDC@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DeleteDC(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?DeleteObject@WARBIRD_DELAY_LOAD@@YAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DeleteObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?EnumDisplaySettingsW@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_EnumDisplaySettingsW(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?FillRect@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEBUtagRECT@@PEAUHBRUSH__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_FillRect(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?GetCurrentObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@I@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetCurrentObject(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?GetDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDC(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?GetDCEx@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@PEAUHRGN__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDCEx(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?GetDIBits@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAUHBITMAP__@@IIPEAXPEAUtagBITMAPINFO@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetDIBits(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5D380; ?GetDesktopWindow@WARBIRD_DELAY_LOAD@@YAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDesktopWindow(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self);
}

// RVA 0x5D380; ?GetDeviceCaps@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetDeviceCaps(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?GetLocaleInfoEx@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetLocaleInfoEx(void* self, const void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D380; ?GetObjectW@WARBIRD_DELAY_LOAD@@YAHPEAXH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetObjectW(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?GetProcessWindowStation@WARBIRD_DELAY_LOAD@@YAPEAUHWINSTA__@@XZ; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetProcessWindowStation(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self);
}

// RVA 0x5D380; ?GetStockObject@WARBIRD_DELAY_LOAD@@YAPEAXH@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetStockObject(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?GetSysColor@WARBIRD_DELAY_LOAD@@YAKH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_GetSysColor(void* self, std::int32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?GetSystemMetrics@WARBIRD_DELAY_LOAD@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetSystemMetrics(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?GetThreadDesktop@WARBIRD_DELAY_LOAD@@YAPEAUHDESK__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetThreadDesktop(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0);
}

// RVA 0x5D380; ?GetUserObjectInformationW@WARBIRD_DELAY_LOAD@@YAHPEAXH0KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetUserObjectInformationW(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5D380; ?GetUserPreferredUILanguages@WARBIRD_DELAY_LOAD@@YAHKPEAKPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetUserPreferredUILanguages(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D380; ?InvalidateRect@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_InvalidateRect(void* self, void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D380; ?LCIDToLocaleName@WARBIRD_DELAY_LOAD@@YAHKPEAGHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_LCIDToLocaleName(void* self, std::uint32_t p0, void* p1, std::int32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D380; ?LocaleNameToLCID@WARBIRD_DELAY_LOAD@@YAKPEBGK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_LocaleNameToLCID(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?MultiByteToWideChar@WARBIRD_DELAY_LOAD@@YAHIKPEBDHPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_MultiByteToWideChar(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, std::int32_t p3, void* p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D380; ?ReleaseDC@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUHDC__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_ReleaseDC(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?SelectObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_SelectObject(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?SetTextColor@WARBIRD_DELAY_LOAD@@YAKPEAUHDC__@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_SetTextColor(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?SleepEx@WARBIRD_DELAY_LOAD@@YAKKH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_SleepEx(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1);
}

// RVA 0x5D380; ?SystemParametersInfoW@WARBIRD_DELAY_LOAD@@YAHIIPEAXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_SystemParametersInfoW(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D380U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D3B0; ?DrawTextExW@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAGHPEAUtagRECT@@IPEAUtagDRAWTEXTPARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DrawTextExW(void* self, void* p0, void* p1, std::int32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D3B0; ?GdiGradientFill@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAU_TRIVERTEX@@KPEAXKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GdiGradientFill(void* self, void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D3B0; ?GetMonitorInfoW@WARBIRD_DELAY_LOAD@@YAHPEAUHMONITOR__@@PEAUtagMONITORINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetMonitorInfoW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1);
}

// RVA 0x5D3B0; ?LogicalToPhysicalPointForPerMonitorDPI@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUtagPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_LogicalToPhysicalPointForPerMonitorDPI(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1);
}

// RVA 0x5D3B0; ?MonitorFromWindow@WARBIRD_DELAY_LOAD@@YAPEAUHMONITOR__@@PEAUHWND__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_MonitorFromWindow(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1);
}

// RVA 0x5D3B0; ?OffsetRect@WARBIRD_DELAY_LOAD@@YAHPEAUtagRECT@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_OffsetRect(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D3B0; ?RedrawWindow@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@PEAUHRGN__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_RedrawWindow(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D3B0; ?SetBkMode@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_SetBkMode(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0, p1);
}

// RVA 0x5D3B0; ?addContents@XmlNode@@UEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0);
}

// RVA 0x5D3B0; ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self, p0);
}

// RVA 0x5D3B0; ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self);
}

// RVA 0x5D3B0; ?getName@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self);
}

// RVA 0x5D3B0; ?getValue@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3B0U)));
    return target(self);
}

// RVA 0x5D3F0; ?MulDiv@WARBIRD_DELAY_LOAD@@YAHHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_MulDiv(void* self, std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D3FC; ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ; PDB internal.
inline void SH_void____class_SH_HANDLE__Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3FCU)));
    target(self);
}

// RVA 0x5D42C; ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D42CU)));
    target(self);
}

// RVA 0x5D45C; ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D45CU)));
    target(self);
}

// RVA 0x5D45C; ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short__class_SP_MEM_unsigned_short____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D45CU)));
    target(self);
}

// RVA 0x5D45C; ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D45CU)));
    target(self);
}

// RVA 0x5D45C; ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D45CU)));
    target(self);
}

// RVA 0x5D9D4; ?ParseIsolationManifest@@YAJPEBU_UNICODE_STRING@@PEAVIsolationConfig@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationManifest(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D9D4U)));
    return target(p0, p1, p2);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationMo_a35547056b86afd6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationMod_6ee8036e7e2dbe6d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IVector_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIAsyncAction@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncAction__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IAsyncInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Private__IComponentStatics2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtend_ad99bf85fa561ab2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@UIVectorStatics@Detail@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__Detail__IVectorStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__08dba93bcfb7c8ae(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_47c326a19b853acb(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_c61ec637b3b00bad(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5DDCC; ?InternalRelease@?$ComPtr@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class__long___cdecl_WaitForCompletion_struct_Windows__Foundation__IAsync_bc2105b915329d92(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCCU)));
    return target(self);
}

// RVA 0x5E060; ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigCapabilityElement(void* p0, bool p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E060U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5E4CC; ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigConsumesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4CCU)));
    return target(p0, p1);
}

// RVA 0x5E784; ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E784U)));
    return target(p0, p1);
}

// RVA 0x5F17C; ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerGroupElement(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F17CU)));
    return target(p0, p1, p2);
}

// RVA 0x5FA94; ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigIsolationElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA94U)));
    return target(p0, p1);
}

// RVA 0x5FE94; ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigMitigationsElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE94U)));
    return target(p0, p1);
}

// RVA 0x60088; ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigOptionElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60088U)));
    return target(p0, p1);
}

// RVA 0x60EA0; ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* IsolationContainer_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60EA0U)));
    return target(self, p0);
}

// RVA 0x61D4C; ?GetPackageCapabilitySid@IsolationContainer@@AEBA_NPEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool IsolationContainer_GetPackageCapabilitySid(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D4CU)));
    return target(self, p0);
}

// RVA 0x6288C; ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z; PDB internal.
inline void IsolationConfig_FreeSidArray(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6288CU)));
    target(p0, p1);
}

// RVA 0x64444; ?IsAllAppPackagesSid@Capability@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool Capability_IsAllAppPackagesSid(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64444U)));
    return target(self);
}

// RVA 0x64A80; ??$ActivateInstance@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@YAJPEAUHSTRING__@@PEAPEAUIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Foundation_ActivateInstance_struct_Windows__ApplicationModel__ExtendedExecution_0da58767e6faf2a7(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A80U)));
    return target(self, p0, p1);
}

// RVA 0x64B1C; ??$CreateExternalVector@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@detail@Internal@Collections@Foundation@Windows@@YAJP8IVectorStatics@Detail@234@EAAJPEAPEAU?$IVector@PEAUHSTRING__@@@234@@ZPEAPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@1234@@Z; PDB internal.
[[nodiscard]] inline std::int32_t detail_CreateExternalVector_struct_HSTRING_____class_Windows__Foundation__Colle_8185467752c3522e(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B1CU)));
    return target(self, p0, p1);
}

// RVA 0x64C40; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__625fd28b970fecc6(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C40U)));
    return target(self, p0);
}

// RVA 0x64D80; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@23@@@YAJPEAU?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__43a7de4a1a415c4a(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D80U)));
    return target(self, p0);
}

// RVA 0x64EC0; ??$MakeAndInitialize@VFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@V1?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJ012@Z@$$V@Details@WRL@Microsoft@@YAJPEAPEAVFTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Details_MakeAndInitialize_class__long___cdecl_WaitForCompletion_struct_Windows__7ab71f4989ed18e8(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64EC0U)));
    return target(self, p0);
}

// RVA 0x657B8; ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t HStringReference_AddOne(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657B8U)));
    return target(p0);
}

// RVA 0x657E0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_38f926c7aac73cf3(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657E0U)));
    return target(self);
}

// RVA 0x657E0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_545e999466769551(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657E0U)));
    return target(self);
}

// RVA 0x657E0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3edcef847cfff58b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657E0U)));
    return target(self);
}

// RVA 0x65800; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65800U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6584C; ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6584CU)));
    return target(p0);
}

// RVA 0x65908; ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAcProcess(void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65908U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x65AB0; ?CreateIsolatedProcessInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessInternal(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65AB0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x65C64; ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C64U)));
    return target(p0, p1);
}

// RVA 0x65D7C; ?CreateIsolationContainerInternal@@YAJPEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolationContainerInternal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D7CU)));
    return target(p0, p1);
}

// RVA 0x65E24; ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateNormalProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65E24U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x65F08; ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRac(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65F08U)));
    return target(p0, p1);
}

// RVA 0x662C0; ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRacProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x662C0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x664E4; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664E4U)));
    target(self, p0, p1, p2);
}

// RVA 0x66528; ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateUiRacProcess(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66528U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66870; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66870U)));
    return target(self, p0);
}

// RVA 0x66894; ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateStringCapabilityVector(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66894U)));
    return target(p0, p1);
}

// RVA 0x6698C; ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@PEAU_STARTUPINFOEXW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateThreadProcAttributeList(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6698CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66C1C; ?GetManifestProperties@@YAXPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISOLATION_MANIFSET_PROPERTIES@@@Z; PDB internal.
inline void global_GetManifestProperties(const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66C1CU)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x66CD0; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66CD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66D30; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D30U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66D8C; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D8CU)));
    return target(p0, p1);
}

// RVA 0x66DE8; ?LogIfFailedMaxAttempts@@YAXKKJPEBG@Z; PDB internal.
inline void global_LogIfFailedMaxAttempts(std::uint32_t p0, std::uint32_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DE8U)));
    target(p0, p1, p2, p3);
}

// RVA 0x66E10; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66E70; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_fa1419795a63b0d0(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E70U)));
    return target(self, p0, p1);
}

// RVA 0x66F00; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ab1de9b8d543314a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F00U)));
    return target(self, p0, p1);
}

// RVA 0x66F90; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_71c5e446dfd094f8(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F90U)));
    return target(self, p0, p1);
}

// RVA 0x67020; ?RaiseException@Details@WRL@Microsoft@@YAXJK@Z; PDB internal.
inline void Details_RaiseException(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67020U)));
    target(self, p0, p1);
}

// RVA 0x67040; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_699a08daf6e74ed4(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67040U)));
    return target(self);
}

// RVA 0x67040; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_d62c5d7b3e08bce6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67040U)));
    return target(self);
}

// RVA 0x67040; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ac5227fe2a1da7ec(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67040U)));
    return target(self);
}

// RVA 0x670B0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670B0U)));
    return target(self, p0);
}

// RVA 0x670D4; ?RestrictTokenIfElevated@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RestrictTokenIfElevated(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670D4U)));
    return target(p0, p1);
}

// RVA 0x6729C; ?RunningInAppContainer@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_RunningInAppContainer() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6729CU)));
    return target();
}

// RVA 0x672F4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x672F4U)));
    return target(self, p0);
}

// RVA 0x67320; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67320U)));
    return target(self, p0);
}

// RVA 0x67350; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67350U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67704; ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAcProcessCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67704U)));
    target(p0);
}

// RVA 0x67770; ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAppContainerCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67770U)));
    target(p0);
}

// RVA 0x677DC; ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogAttributeListGenerationError(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x677DCU)));
    target(p0, p1);
}

// RVA 0x67854; ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z; PDB internal.
inline void TelemetryHelper_LogContainerNotFoundError(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67854U)));
    target(p0);
}

// RVA 0x678C0; ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolatedProcessSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x678C0U)));
    target();
}

// RVA 0x67920; ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67920U)));
    target();
}

// RVA 0x67980; ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogCreateNormalProcessError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67980U)));
    target(p0);
}

// RVA 0x679EC; ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogDeleteContainerError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679ECU)));
    target(p0);
}

// RVA 0x67A58; ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogDeleteIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A58U)));
    target();
}

// RVA 0x67AB8; ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogIsolatedProcessTokenCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67AB8U)));
    target(p0, p1);
}

// RVA 0x67B30; ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B30U)));
    target(p0, p1);
}

// RVA 0x67BA8; ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRestrictedAppContainerCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67BA8U)));
    target(p0, p1);
}

// RVA 0x67C20; ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogUiRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C20U)));
    target(p0, p1);
}

// RVA 0x67C98; ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogUnknownParsingError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C98U)));
    target(p0);
}

// RVA 0x67DEC; ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z; PDB internal.
inline void global_ScFreeTriggerInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67DECU)));
    target(p0);
}

// RVA 0x6807C; ?ScMapRpcError@@YAKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScMapRpcError(std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6807CU)));
    return target(p0, p1);
}

// RVA 0x69CA8; ?IsTextChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTextChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CA8U)));
    return target(p0);
}

// RVA 0x69CE8; ?IsValidChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CE8U)));
    return target(p0);
}

// RVA 0x69D2C; ?IsValidFirstIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidFirstIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D2CU)));
    return target(p0);
}

// RVA 0x69D58; ?IsValidIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D58U)));
    return target(p0);
}

// RVA 0x69D9C; ?IsWhitespace@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWhitespace(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D9CU)));
    return target(p0);
}

// RVA 0x69DC4; ?abandonCur@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_abandonCur(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69DC4U)));
    target(self);
}

// RVA 0x69E08; ?construct@XmlInputBuffer@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69E08U)));
    return target();
}

// RVA 0x69E94; ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_construct(void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69E94U)));
    return target(p0, p1, p2);
}

// RVA 0x69F78; ?eat@XmlInputBuffer@@QEAAXK@Z; PDB internal.
inline void XmlInputBuffer_eat(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69F78U)));
    target(self, p0);
}

// RVA 0x69FB8; ?eatString@XmlInputBuffer@@QEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_eatString(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69FB8U)));
    return target(self);
}

// RVA 0x6A05C; ?eatWhitespace@XmlInputBuffer@@QEAAXXZ; PDB internal.
inline void XmlInputBuffer_eatWhitespace(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A05CU)));
    target(self);
}

// RVA 0x6A0F0; ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A0F0U)));
    return target(p0, p1);
}

// RVA 0x6A65C; ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A65CU)));
    return target(p0, p1);
}

// RVA 0x6A85C; ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A85CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6AA7C; ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA7CU)));
    return target(p0, p1);
}

// RVA 0x6AE74; ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE74U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6B560; ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B560U)));
    return target(p0, p1);
}

// RVA 0x6B70C; ?popMode@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_popMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B70CU)));
    target(self);
}

// RVA 0x6B78C; ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlInputBuffer_postBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B78CU)));
    return target(self, p0, p1);
}

// RVA 0x6B8C0; ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlStreamProcessor_processBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B8C0U)));
    return target(self, p0, p1);
}

// RVA 0x6BAA0; ?reportError@XmlParserState@@QEAAXPEBG@Z; PDB internal.
inline void XmlParserState_reportError(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BAA0U)));
    target(self, p0);
}

// RVA 0x6BAC0; ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_retrieveDocument(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BAC0U)));
    return target(self);
}

// RVA 0x6BB54; ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z; PDB internal.
inline void XmlParserState_setCur(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BB54U)));
    target(self, p0);
}

// RVA 0x6C080; ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C080U)));
    return target(self, p0);
}

// RVA 0x6C090; ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C090U)));
    return target(self, p0);
}

// RVA 0x6C0A0; ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C0A0U)));
    return target(self, p0);
}

// RVA 0x6C1A0; ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C1A0U)));
    return target(self, p0);
}

// RVA 0x6C200; ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C200U)));
    return target(self, p0);
}

// RVA 0x6C268; ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNodeSet(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C268U)));
    return target(self, p0);
}

// RVA 0x6C2F8; ?append@XmlListNode@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlListNode_append(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C2F8U)));
    return target(self, p0);
}

// RVA 0x6C318; ?construct@XmlDocument@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C318U)));
    return target();
}

// RVA 0x6C394; ?construct@XmlTagPair@@SAPEAV1@PEAG@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_construct(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C394U)));
    return target(p0);
}

// RVA 0x6C420; ?deleteList@XmlListNode@@QEAAXXZ; PDB internal.
inline void XmlListNode_deleteList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C420U)));
    target(self);
}

// RVA 0x6C460; ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C460U)));
    return target(self);
}

// RVA 0x6C460; ?getName@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C460U)));
    return target(self);
}

// RVA 0x6C460; ?getName@XmlProcInst@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlProcInst_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C460U)));
    return target(self);
}

// RVA 0x6C460; ?getName@XmlTagPair@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlTagPair_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C460U)));
    return target(self);
}

// RVA 0x6C470; ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C470U)));
    return target(self);
}

// RVA 0x6C470; ?getValue@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C470U)));
    return target(self);
}

// RVA 0x6C480; ?getParent@XmlNode@@UEAAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getParent(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C480U)));
    return target(self);
}

// RVA 0x6C4F0; ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorNext(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C4F0U)));
    return target(self, p0);
}

// RVA 0x6C514; ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorReset(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C514U)));
    return target(self, p0);
}

// RVA 0x6C530; ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C530U)));
    return target(self, p0);
}

// RVA 0x6C5C0; ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C5C0U)));
    return target(self, p0);
}

// RVA 0x6C630; ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C630U)));
    return target(self, p0);
}

// RVA 0x6C690; ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C690U)));
    return target(self, p0);
}

// RVA 0x6C720; ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C720U)));
    return target(self, p0);
}

// RVA 0x6C890; ?output@XmlText@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C890U)));
    return target(self, p0);
}

// RVA 0x6C8B0; ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlAttr_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C8B0U)));
    return target(self);
}

// RVA 0x6C950; ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlComment_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C950U)));
    return target(self);
}

// RVA 0x6C9C0; ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C9C0U)));
    return target(self);
}

// RVA 0x6C9D0; ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlProcInst_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C9D0U)));
    return target(self);
}

// RVA 0x6CA70; ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA70U)));
    return target(self);
}

// RVA 0x6CAC0; ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlText_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CAC0U)));
    return target(self);
}

// RVA 0x6CB30; ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlAttr_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB30U)));
    return target(self, p0);
}

// RVA 0x6CC10; ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlComment_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC10U)));
    return target(self, p0);
}

// RVA 0x6CCA0; ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlDocument_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CCA0U)));
    return target(self, p0);
}

// RVA 0x6CD30; ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD30U)));
    return target(self, p0);
}

// RVA 0x6CE20; ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlProcInst_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CE20U)));
    return target(self, p0);
}

// RVA 0x6CF00; ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF00U)));
    return target(self, p0);
}

// RVA 0x6D000; ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlText_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D000U)));
    return target(self, p0);
}

// RVA 0x6D090; ?release@ObjBase@@UEAAXXZ; PDB internal.
inline void ObjBase_release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D090U)));
    target(self);
}

} // namespace windissect_calls

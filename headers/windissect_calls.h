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
if (live_timestamp != 1281759895U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "cf248c3c3e087f1eac27603fffec9027be309b7eca6263cdc5f59a1b7136fed1"; }

// RVA 0x1174; ?EtwpQueryAllTraces@@YAKPEAPEAU_EVENT_TRACE_PROPERTIES@@KPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryAllTraces(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1174U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1274; ?EtwpCleanupRealTimeState@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupRealTimeState(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1274U)));
    target(p0);
}

// RVA 0x1450; ?EtwpRealTimeDisconnect@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpRealTimeDisconnect(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1450U)));
    target(p0);
}

// RVA 0x85C8; ?wil_details_StagingConfig_AreAnyFeaturesConfigured@@YAHPEAUwil_details_StagingConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_AreAnyFeaturesConfigured(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85C8U)));
    return target(p0);
}

// RVA 0x8618; ?wil_details_StagingConfig_QueryFeatureState@@YAHPEAUwil_details_StagingConfig@@PEAUwil_FeatureState@@IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_QueryFeatureState(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8618U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x9DC4; ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtQueryWnfStateData(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA884; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA884U)));
    return target();
}

// RVA 0xB024; ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScQueryServiceConfigEx(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB024U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xBC8C; ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScProcessServiceHandleClose(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC8CU)));
    return target(p0, p1);
}

// RVA 0xBD08; ?ScCloseNotifyServiceStatusChangeLight@@YAXPEAUSC_HANDLE__@@@Z; PDB internal.
inline void global_ScCloseNotifyServiceStatusChangeLight(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD08U)));
    target(p0);
}

// RVA 0xBE50; ?ScSQMServiceList@@YAXPEBGK@Z; PDB internal.
inline void global_ScSQMServiceList(const void* p0, std::uint32_t p1) {
    using Fn = void (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBE50U)));
    target(p0, p1);
}

// RVA 0xBFA4; ?ScWaitForStart@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScWaitForStart() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFA4U)));
    return target();
}

// RVA 0xC66C; ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z; PDB internal.
inline void global_ScFreeTriggerInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC66CU)));
    target(p0);
}

// RVA 0xC728; ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCopyTriggerInfo(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC728U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD280; ?EtwpCacheMaxLogger@@YAXXZ; PDB internal.
inline void global_EtwpCacheMaxLogger() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD280U)));
    target();
}

// RVA 0xD320; ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD320U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD3B0; ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD3B0U)));
    return target(p0, p1, p2);
}

// RVA 0xD69C; ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTable(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD69CU)));
    return target(p0);
}

// RVA 0xD824; ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpHeapPush(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD824U)));
    target(p0, p1);
}

// RVA 0xD8CC; ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpInsertBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD8CCU)));
    target(p0, p1);
}

// RVA 0xD948; ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetNextEvent(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint8_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD948U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xE610; ?EtwpAddBufferToStream@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpAddBufferToStream(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE610U)));
    target(p0, p1);
}

// RVA 0xE904; ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapResortFromTop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE904U)));
    target(p0);
}

// RVA 0xEAF4; ?EtwpGetComparableEventTimeStamp@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
inline void global_EtwpGetComparableEventTimeStamp(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAF4U)));
    target(p0, p1, p2);
}

// RVA 0xEC44; ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpUpdateStreamQpcDelta(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC44U)));
    target(p0);
}

// RVA 0xEC7C; ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC7CU)));
    target(p0, p1);
}

// RVA 0xECEC; ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpUpdateBufferEntryQpcDelta(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xECECU)));
    target(p0, p1);
}

// RVA 0xED28; ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsQpcDeltaEvent(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED28U)));
    return target(p0);
}

// RVA 0xED40; ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEventEx(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED40U)));
    return target(p0);
}

// RVA 0xF040; ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetNextBuffer(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF040U)));
    return target(p0);
}

// RVA 0xF1C0; ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpLookupNextBufferIndex(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF1C0U)));
    return target(p0);
}

// RVA 0xF424; ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpValidateBuffer(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF424U)));
    return target(p0, p1);
}

// RVA 0xF454; ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF454U)));
    return target(p0, p1);
}

// RVA 0xF6B0; ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEvent(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF6B0U)));
    return target(p0);
}

// RVA 0xFCD0; ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCurrentBuffer(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFCD0U)));
    return target(p0, p1);
}

// RVA 0x101C4; ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetEventSequence(void* p0, void* p1, void* p2) {
    using Fn = std::uint8_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x101C4U)));
    return target(p0, p1, p2);
}

// RVA 0x101E4; ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapPop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x101E4U)));
    target(p0);
}

// RVA 0x10210; ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_ETL_VER_LESS_THAN_1_3(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10210U)));
    return target(p0);
}

// RVA 0x10228; ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChangeLight(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10228U)));
    return target(p0, p1, p2);
}

// RVA 0x10424; ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChange(void* p0, std::int32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10424U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x10614; ?ScGetClientProcessIdentifier@@YAKPEAUSC_HANDLE__@@PEAT_USERVICE_NOTIFY_CLIENT_IDENTIFIERS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetClientProcessIdentifier(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10614U)));
    return target(p0, p1, p2);
}

// RVA 0x10700; ?ScClientBindToServer@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServer(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10700U)));
    return target(p0, p1);
}

// RVA 0x10A54; ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetupRealTimeContext(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10A54U)));
    return target(p0);
}

// RVA 0x10D48; ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScOpenServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10D48U)));
    return target(p0);
}

// RVA 0x10E90; ?ScDispatcherLoop@@YAXPEAPEAX@Z; PDB internal.
inline void global_ScDispatcherLoop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10E90U)));
    target(p0);
}

// RVA 0x11740; ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetDispatchEntry(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11740U)));
    return target(p0, p1);
}

// RVA 0x118A8; ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustSidState(void* p0, std::int32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x118A8U)));
    return target(p0, p1, p2);
}

// RVA 0x11B48; ?ScCheckServiceSids@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCheckServiceSids() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11B48U)));
    return target();
}

// RVA 0x11D68; ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableW(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11D68U)));
    return target(p0, p1);
}

// RVA 0x11ED8; ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScReadServiceAliasFromRegistry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11ED8U)));
    return target(p0, p1, p2);
}

// RVA 0x124EC; ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStopLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x124ECU)));
    return target(p0, p1, p2);
}

// RVA 0x126BC; ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessLogHeader(void* p0, std::uint32_t p1, std::uint8_t p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x126BCU)));
    return target(p0, p1, p2);
}

// RVA 0x1318C; ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventTrace(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1318CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x133F0; ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateCurrentTime(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x133F0U)));
    target(p0, p1, p2);
}

// RVA 0x13424; ?EtwpPacketToGuid@@YAPEBU_GUID@@PEAU_WMI_TRACE_PACKET@@@Z; PDB internal.
[[nodiscard]] inline const void* global_EtwpPacketToGuid(void* p0) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13424U)));
    return target(p0);
}

// RVA 0x13450; ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCloseServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13450U)));
    return target(p0);
}

// RVA 0x1348C; ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStartLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1348CU)));
    return target(p0, p1, p2);
}

// RVA 0x13578; ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyFlagExtensions(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13578U)));
    return target(p0, p1, p2);
}

// RVA 0x13594; ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpCopyPropertiesToInfo(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13594U)));
    target(p0, p1);
}

// RVA 0x1362C; ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckFlagExtensions(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1362CU)));
    return target(p0, p1);
}

// RVA 0x1365C; ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateLogFileMode(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1365CU)));
    return target(p0, p1);
}

// RVA 0x13738; ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z; PDB internal.
inline void global_EtwpCopyInfoToProperties(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13738U)));
    target(p0, p1);
}

// RVA 0x137DC; ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckForEnoughFreeSpace(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x137DCU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x13A84; ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateTimeMultipler(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13A84U)));
    target(p0);
}

// RVA 0x13AC4; ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCalculateMaxStreams(std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13AC4U)));
    return target(p0, p1);
}

// RVA 0x13B84; ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpHeapCreate(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13B84U)));
    return target(p0);
}

// RVA 0x13BB0; ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScLowerThreadPriorityAndResume(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13BB0U)));
    return target(p0, p1);
}

// RVA 0x14160; ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfo(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14160U)));
    return target(p0, p1);
}

// RVA 0x142F8; ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpAllocateTraceHandle(std::uint8_t p0) {
    using Fn = void* (*)(std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x142F8U)));
    return target(p0);
}

// RVA 0x1441C; ?EtwpQueryMaximumProcessors@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryMaximumProcessors() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1441CU)));
    return target();
}

// RVA 0x14464; ?EtwpGenerateLogHeaderForRealtime@@YAKPEAGPEAU_TRACE_LOGFILE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateLogHeaderForRealtime(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14464U)));
    return target(p0, p1, p2);
}

// RVA 0x14658; ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpGetTimeZoneInformation(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14658U)));
    return target(p0);
}

// RVA 0x147C0; ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpFreeTraceContextWithLock(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x147C0U)));
    target(p0);
}

// RVA 0x14888; ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
inline void global_EtwpCleanupTraceLog(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14888U)));
    target(p0, p1);
}

// RVA 0x14A08; ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6ff6b228e1326320(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A08U)));
    target(self);
}

// RVA 0x14A30; ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpCleanupStreamList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A30U)));
    target(p0);
}

// RVA 0x14C20; ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventRecord(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14C20U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x17038; ?Release@DeviceCapabilitySids@@SAXXZ; PDB internal.
inline void DeviceCapabilitySids_Release() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17038U)));
    target();
}

// RVA 0x170FC; ?Release@MitigationOptionNames@@SAXXZ; PDB internal.
inline void MitigationOptionNames_Release() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x170FCU)));
    target();
}

// RVA 0x18180; ?wil_details_ModifyFeatureData@@YAHPEATwil_details_FeaturePropertyCache@@P6AH0PEAX@Z1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_ModifyFeatureData(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18180U)));
    return target(p0, p1, p2);
}

// RVA 0x18200; ?ScInitOnceSQMServiceList@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitOnceSQMServiceList(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18200U)));
    return target(p0, p1, p2);
}

// RVA 0x188A0; ?wil_details_SetPropertyFlagCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyFlagCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188A0U)));
    return target(p0, p1);
}

// RVA 0x18B80; ?wil_details_SetEnabledAndHasNotificationStateCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetEnabledAndHasNotificationStateCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B80U)));
    return target(p0, p1);
}

// RVA 0x19850; ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustServiceMainThreadPriority(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19850U)));
    return target(p0);
}

// RVA 0x1993C; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1993CU)));
    target(p0);
}

// RVA 0x1993C; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1993CU)));
    target(p0);
}

// RVA 0x1993C; ?MemoryFree@@YAXPEAX@Z; PDB internal.
inline void global_MemoryFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1993CU)));
    target(p0);
}

// RVA 0x1993C; ?free@XWinRT@@YAXPEAX@Z; PDB internal.
inline void XWinRT_free(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1993CU)));
    target(self, p0);
}

// RVA 0x19968; ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAddFileStream(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19968U)));
    return target(p0, p1);
}

// RVA 0x19C74; ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpFixupLoggerStrings(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19C74U)));
    target(p0);
}

// RVA 0x19CD0; ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z; PDB internal.
inline void global_ScNotifyServiceStatusChangeApc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CD0U)));
    target(p0, p1, p2);
}

// RVA 0x19E00; ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadA(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E00U)));
    return target(p0);
}

// RVA 0x19E00; ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadW(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E00U)));
    return target(p0);
}

// RVA 0x1A380; ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetLastBufferWithMarker(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A380U)));
    return target(p0);
}

// RVA 0x1A484; ?ScRemoveDispatchEntry@@YAKPEAUSC_HANDLE__@@PEAPEAX1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScRemoveDispatchEntry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A484U)));
    return target(p0, p1, p2);
}

// RVA 0x1A5C4; ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpFlushLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A5C4U)));
    return target(p0, p1, p2);
}

// RVA 0x1BBB0; ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z; PDB internal.
inline void global_EtwpDefaultEventCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBB0U)));
    target(p0);
}

// RVA 0x1BBC0; ?addContents@XmlNode@@UEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self, p0);
}

// RVA 0x1BBC0; ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self, p0);
}

// RVA 0x1BBC0; ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self);
}

// RVA 0x1BBC0; ?getName@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self);
}

// RVA 0x1BBC0; ?getValue@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self);
}

// RVA 0x1BBF0; ?GetTrustLevel@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__790ceaf84fc53d53(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBF0U)));
    return target(self, p0);
}

// RVA 0x1BBF0; ?GetTrustLevel@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_7774ef9fe6184830(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBF0U)));
    return target(self, p0);
}

// RVA 0x1BBF0; ?GetTrustLevel@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_15621035d065e0ed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBF0U)));
    return target(self, p0);
}

// RVA 0x1BC00; ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC00U)));
    return target(self);
}

// RVA 0x1BC00; ?getName@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC00U)));
    return target(self);
}

// RVA 0x1BC00; ?getName@XmlProcInst@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlProcInst_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC00U)));
    return target(self);
}

// RVA 0x1BC00; ?getName@XmlTagPair@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlTagPair_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC00U)));
    return target(self);
}

// RVA 0x1BC10; ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC10U)));
    return target(self);
}

// RVA 0x1BC10; ?getValue@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC10U)));
    return target(self);
}

// RVA 0x1BC20; ?getParent@XmlNode@@UEAAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getParent(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC20U)));
    return target(self);
}

// RVA 0x1BF0C; ?ScNotifyNdr@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyNdr() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF0CU)));
    return target();
}

// RVA 0x1C008; ?ScMapRpcError@@YAKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScMapRpcError(std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C008U)));
    return target(p0, p1);
}

// RVA 0x1C0BC; ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBufferInPlace(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C0BCU)));
    return target(p0, p1);
}

// RVA 0x1C238; ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableA(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C238U)));
    return target(p0, p1);
}

// RVA 0x1C44C; ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScConvertToUnicode(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C44CU)));
    return target(p0, p1);
}

// RVA 0x1C5E8; ?EtwpDeliverDebugInfoEvents@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpDeliverDebugInfoEvents(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C5E8U)));
    target(p0, p1);
}

// RVA 0x1C664; ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z; PDB internal.
inline void global_EtwpDoEventCallbacks(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C664U)));
    target(p0, p1);
}

// RVA 0x1EFE0; ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsW(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EFE0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x20618; ?Attach@?$SP@EV?$SP_MEM@E@@@@QEAAXPEAE@Z; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20618U)));
    target(self, p0);
}

// RVA 0x20618; ?Attach@?$SP@KV?$SP_MEM@K@@@@QEAAXPEAK@Z; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20618U)));
    target(self, p0);
}

// RVA 0x20618; ?Attach@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXPEAPEAG@Z; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20618U)));
    target(self, p0);
}

// RVA 0x20670; ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20670U)));
    target(self);
}

// RVA 0x20670; ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short__class_SP_MEM_unsigned_short____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20670U)));
    target(self);
}

// RVA 0x20670; ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20670U)));
    target(self);
}

// RVA 0x20670; ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20670U)));
    target(self);
}

// RVA 0x206D4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x206D4U)));
    return target(self, p0);
}

// RVA 0x206FC; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x206FCU)));
    return target(self, p0);
}

// RVA 0x2C8C0; ?wil_details_SetHasNotificationStateCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetHasNotificationStateCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C8C0U)));
    return target(p0, p1);
}

// RVA 0x2C8F0; ?wil_details_SetPropertyCacheOpportunityCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyCacheOpportunityCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C8F0U)));
    return target(p0, p1);
}

// RVA 0x2C9F0; ?wil_details_SetPropertyCacheUsageCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyCacheUsageCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C9F0U)));
    return target(p0, p1);
}

// RVA 0x2CB34; ?wil_details_StagingConfigFeature_HasUniqueState@@YAHPEBUwil_details_StagingConfigFeature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfigFeature_HasUniqueState(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CB34U)));
    return target(p0);
}

// RVA 0x4BA20; ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsA(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA20U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4DB50; ?ScCompareServiceTags@@YAHPEAXPEBX1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScCompareServiceTags(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB50U)));
    return target(p0, p1, p2);
}

// RVA 0x4DB7C; ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetServiceTagsReferencingModule(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB7CU)));
    return target(p0, p1, p2);
}

// RVA 0x4DE4C; ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingTCP(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE4CU)));
    return target(p0, p1);
}

// RVA 0x4E110; ?ScInsertServerName@@YAXPEAXH@Z; PDB internal.
inline void global_ScInsertServerName(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E110U)));
    target(p0, p1);
}

// RVA 0x4E288; ?ScLookupServerName@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScLookupServerName(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E288U)));
    return target(p0);
}

// RVA 0x4E41C; ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z; PDB internal.
inline void global_ScAddCreatedDeletedServiceNames(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E41CU)));
    target(p0, p1, p2);
}

// RVA 0x4E574; ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScAddRemoveCallbackPendingBlock(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E574U)));
    return target(p0, p1, p2);
}

// RVA 0x4E650; ?ScApcNotifyCallback@@YAXPEAX00@Z; PDB internal.
inline void global_ScApcNotifyCallback(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E650U)));
    target(p0, p1, p2);
}

// RVA 0x4E6E8; ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScCleanupNotifyList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6E8U)));
    target(p0);
}

// RVA 0x4E780; ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z; PDB internal.
inline void global_ScCommonNotifyCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E780U)));
    target(p0);
}

// RVA 0x4E970; ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyList(void* p0, void* p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E970U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4EBDC; ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyResults(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBDCU)));
    return target(p0, p1, p2);
}

// RVA 0x4ED60; ?ScGetNotifyThread@@YAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED60U)));
    return target(p0);
}

// RVA 0x4EE88; ?ScInitializeNotify@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitializeNotify() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EE88U)));
    return target();
}

// RVA 0x4EEEC; ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScNotifyThreadCallback(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEECU)));
    target(p0, p1);
}

// RVA 0x4F0A8; ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z; PDB internal.
inline void global_ScRundownNotifyList(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0A8U)));
    target(p0, p1);
}

// RVA 0x4F3C0; ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z; PDB internal.
inline void global_EtwpCopyLogHeader(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F3C0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4F624; ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCallbackRoutine(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F624U)));
    return target(p0);
}

// RVA 0x4F8D8; ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_486ea0db29f02bd8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F8D8U)));
    target(self);
}

// RVA 0x4F9AC; ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_8e95d39c8dc869c2(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F9ACU)));
    return target(self, p0);
}

// RVA 0x4FE54; ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateFilterDescriptors(std::uint8_t p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint8_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE54U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x51BA8; ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateHeaderEventForRealtime(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51BA8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x51D00; ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z; PDB internal.
inline void global_EtwpAddSystemExtendedItems(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D00U)));
    target(p0, p1, p2, p3);
}

// RVA 0x51DD8; ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupCompression(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DD8U)));
    target(p0);
}

// RVA 0x51E20; ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpDecompressStreamBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E20U)));
    return target(p0);
}

// RVA 0x51F1C; ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpInitializeCompression(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F1CU)));
    return target(p0);
}

// RVA 0x51F8C; ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpIncrementLoggerFile(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F8CU)));
    return target(p0, p1, p2);
}

// RVA 0x51FF0; ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpUpdateLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51FF0U)));
    return target(p0, p1, p2);
}

// RVA 0x52054; ?EtwpChangePrivs@@YAKEPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpChangePrivs(std::uint8_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52054U)));
    return target(p0, p1);
}

// RVA 0x521A8; ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGuidToString(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void* (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x521A8U)));
    return target(p0, p1, p2);
}

// RVA 0x52258; ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetOrAddAce(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, std::uint8_t p4) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52258U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x524B0; ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetWmiGuidSecurity(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x524B0U)));
    return target(p0, p1, p2);
}

// RVA 0x5282C; ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpSysConfigRundown(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5282CU)));
    return target(p0, p1);
}

// RVA 0x52878; ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTableCompressedBufferingMode(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52878U)));
    return target(p0);
}

// RVA 0x56A84; ?Attach@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXPEAE@Z; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A84U)));
    target(self, p0);
}

// RVA 0x56ACC; ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ; PDB internal.
inline void SH_void____class_SH_HANDLE__Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56ACCU)));
    target(self);
}

// RVA 0x56AF4; ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56AF4U)));
    target(self);
}

// RVA 0x57A50; ?ParseEmbeddedIsolationManifest@@YAJPEBGPEAVIsolationConfig@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseEmbeddedIsolationManifest(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A50U)));
    return target(p0, p1, p2);
}

// RVA 0x584C4; ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtUpdateWnfStateData(const void* p0, const void* p1, std::uint32_t p2, const void* p3, const void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(const void*, const void*, std::uint32_t, const void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x584C4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x58558; ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_FireNotification(void* p0, std::uint32_t p1, std::uint16_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58558U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5A86C; ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* IsolationContainer_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A86CU)));
    return target(self, p0);
}

// RVA 0x5B014; ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z; PDB internal.
inline void IsolationConfig_FreeSidArray(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B014U)));
    target(p0, p1);
}

// RVA 0x5B438; ?IsAllAppPackagesSid@Capability@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool Capability_IsAllAppPackagesSid(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B438U)));
    return target(self);
}

// RVA 0x5D8B4; ?CppAbort@@YAXPEBD@Z; PDB internal.
inline void global_CppAbort(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D8B4U)));
    target(p0);
}

// RVA 0x5DA10; ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigCapabilityElement(void* p0, bool p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA10U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5E0A0; ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigConsumesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E0A0U)));
    return target(p0, p1);
}

// RVA 0x5E414; ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E414U)));
    return target(p0, p1);
}

// RVA 0x5EE44; ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerGroupElement(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE44U)));
    return target(p0, p1, p2);
}

// RVA 0x5F724; ?ParseIsolationConfigInterfaceElement@@YAHPEAVXmlNode@@_NPEAVInterface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigInterfaceElement(void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F724U)));
    return target(p0, p1, p2);
}

// RVA 0x5FC40; ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigIsolationElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC40U)));
    return target(p0, p1);
}

// RVA 0x5FFC0; ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigMitigationsElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FFC0U)));
    return target(p0, p1);
}

// RVA 0x601BC; ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigOptionElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x601BCU)));
    return target(p0, p1);
}

// RVA 0x606E0; ?ParseIsolationConfigProducesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigProducesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x606E0U)));
    return target(p0, p1);
}

// RVA 0x60AC0; ??$?0PEAUHSTRING__@@@?$AutoValue@PEAUHSTRING__@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@@XWinRT@@QEAA@AEBQEAUHSTRING__@@PEAJ@Z; PDB internal.
inline void AutoValue_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__0a878847daa05db0(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60AC0U)));
    target(self, p0, p1);
}

// RVA 0x60BA0; ??$As@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@QEBAJV?$ComPtrRef@V?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@@Details@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__f1549eccb5bfecbb(const void* self, void* p0) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60BA0U)));
    return target(self, p0);
}

// RVA 0x60BE4; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$00@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_1__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_85f358a583355dc3(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60BE4U)));
    return target(p0, p1, p2);
}

// RVA 0x60C8C; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_e924df1b72fc15b2(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60C8CU)));
    return target(p0, p1, p2);
}

// RVA 0x60D3C; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_e2324f74751c73ba(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D3CU)));
    return target(p0, p1, p2);
}

// RVA 0x60DEC; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_990b1f8e36060072(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60DECU)));
    return target(p0, p1, p2);
}

// RVA 0x61AE8; ??$_Cleanup@I@Detail@Collections@Foundation@Windows@@YAXPEAPEAUHSTRING__@@I@Z; PDB internal.
inline void Detail__Cleanup_unsigned_int(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61AE8U)));
    target(self, p0, p1);
}

// RVA 0x61B24; ??$_IteratorGetMany@U?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IIterator_impl@PEAUHSTRING__@@$00@123@IPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__IteratorGetMany_struct_Windows__Foundation__Collections__IIterator_impl_5027a027c26727c7(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61B24U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61BF4; ??$_VectorGetMany@U?$IVectorView_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVectorView_impl@PEAUHSTRING__@@$00@123@IIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorGetMany_struct_Windows__Foundation__Collections__IVectorView_impl_aa12f3211315c774(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61BF4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61BF4; ??$_VectorGetMany@U?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVector_impl@PEAUHSTRING__@@$00@123@IIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorGetMany_struct_Windows__Foundation__Collections__IVector_impl_str_9e5d573d7d0a5e83(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61BF4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61CD4; ??$_VectorReplaceAll@U?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVector_impl@PEAUHSTRING__@@$00@123@IPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorReplaceAll_struct_Windows__Foundation__Collections__IVector_impl__6acdd344e2363205(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x627D8; ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t HStringReference_AddOne(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627D8U)));
    return target(p0);
}

// RVA 0x62810; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_cc807d7a851d40b6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62810U)));
    return target(self);
}

// RVA 0x62810; ?AddRef@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__b63505ade54f6c91(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62810U)));
    return target(self);
}

// RVA 0x62860; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_b6fb308013c1fc2d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62860U)));
    return target(self);
}

// RVA 0x62860; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_54339a9e3f08b72e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62860U)));
    return target(self);
}

// RVA 0x62860; ?AddRef@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_ac1933bd42a98588(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62860U)));
    return target(self);
}

// RVA 0x62860; ?AddRef@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_236bc74a4151f62f(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62860U)));
    return target(self);
}

// RVA 0x628B0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_38f926c7aac73cf3(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628B0U)));
    return target(self);
}

// RVA 0x628B0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_545e999466769551(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628B0U)));
    return target(self);
}

// RVA 0x628B0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3edcef847cfff58b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628B0U)));
    return target(self);
}

// RVA 0x628C0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_98df10fd705c9c9b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628C0U)));
    return target(self);
}

// RVA 0x628D0; ?Append@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_245ea4dac9265d4b(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628D0U)));
    return target(self, p0);
}

// RVA 0x628E4; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00UIWeakReferenceSource@@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_IWeakRe_3766228a1e666bee(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62940; ?Clear@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_54baa8499612e254(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62940U)));
    return target(self);
}

// RVA 0x62A14; ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A14U)));
    return target(p0);
}

// RVA 0x62AC8; ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAcProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62AC8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x62C24; ?CreateIsolatedProcessInternal@@YAJPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessInternal(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C24U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x62D58; ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D58U)));
    return target(p0, p1);
}

// RVA 0x62E0C; ?CreateIsolationContainerInternal@@YAJPEBG0PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolationContainerInternal(const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62E0CU)));
    return target(p0, p1, p2);
}

// RVA 0x62EA0; ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateNormalProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62EA0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x62F74; ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRac(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62F74U)));
    return target(p0, p1);
}

// RVA 0x63368; ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRacProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63368U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x6355C; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6355CU)));
    target(self, p0, p1, p2);
}

// RVA 0x635A4; ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateUiRacProcess(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x635A4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x638C0; ?CreateWeakReference@Details@WRL@Microsoft@@YAPEAVWeakReferenceImpl@123@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline void* Details_CreateWeakReference(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x638C0U)));
    return target(self, p0);
}

// RVA 0x63900; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63900U)));
    return target(self, p0);
}

// RVA 0x63930; ?First@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_896acfa1c6734cd2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63930U)));
    return target(self, p0);
}

// RVA 0x63980; ?First@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_f45fa579755e445f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63980U)));
    return target(self, p0);
}

// RVA 0x639FC; ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateStringCapabilityVector(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x639FCU)));
    return target(p0, p1);
}

// RVA 0x63AD8; ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_STARTUPINFOEXW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateThreadProcAttributeList(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AD8U)));
    return target(p0, p1, p2);
}

// RVA 0x63CE0; ?GetAt@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_7bb2c4f330d07bad(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63CE0U)));
    return target(self, p0, p1);
}

// RVA 0x63D40; ?GetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_5962ce14f29adbe8(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63D40U)));
    return target(self, p0, p1);
}

// RVA 0x63DF0; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_88637b10331f0121(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63DF0U)));
    return target(self, p0, p1);
}

// RVA 0x63DF0; ?GetIids@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__7bc515d5fbab1304(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63DF0U)));
    return target(self, p0, p1);
}

// RVA 0x63E60; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_c5d13eabc4ac1b38(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E60U)));
    return target(self, p0, p1);
}

// RVA 0x63E60; ?GetIids@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_8c0ff1f14c2a8f6e(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E60U)));
    return target(self, p0, p1);
}

// RVA 0x63EE0; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_47b2bef3f83a23c9(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63EE0U)));
    return target(self, p0, p1);
}

// RVA 0x63EE0; ?GetIids@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_1da0969aeffc3637(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63EE0U)));
    return target(self, p0, p1);
}

// RVA 0x63F60; ?GetMany@?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IIterator_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63F70; ?GetMany@?$IVectorView_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVectorView_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63F70; ?GetMany@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVector_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63F80; ?GetMany@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__6024e3b2062918b8(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x640B0; ?GetMany@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_acf61cbe958cb81f(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64140; ?GetMany@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_9c7413ce920e9282(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64140U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64300; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64300U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x64360; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_30d47f0d104fd04d(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64360U)));
    return target(self, p0);
}

// RVA 0x64360; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_e154fbf8ef0b6cc4(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64360U)));
    return target(self, p0);
}

// RVA 0x64360; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_a1a135d40dacd515(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64360U)));
    return target(self, p0);
}

// RVA 0x64390; ?GetRuntimeClassName@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__0d5815c97cf53570(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64390U)));
    return target(self, p0);
}

// RVA 0x643B0; ?GetRuntimeClassName@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_c0bac71644bb00bf(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643B0U)));
    return target(self, p0);
}

// RVA 0x643D0; ?GetRuntimeClassName@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_48db2a6fcfaae6be(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643D0U)));
    return target(self, p0);
}

// RVA 0x643F0; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_51a78a42711c6d1a(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F0U)));
    return target(self, p0);
}

// RVA 0x643F0; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_43d5706239b9742f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F0U)));
    return target(self, p0);
}

// RVA 0x643F0; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_06ff13fc7fe90da2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F0U)));
    return target(self, p0);
}

// RVA 0x64420; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64420U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x64480; ?GetView@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IVectorView@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_7b56ae2c8a24fcd8(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64480U)));
    return target(self, p0);
}

// RVA 0x64560; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_e520d51e32faa3b3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64560U)));
    return target(self, p0);
}

// RVA 0x64640; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_170067fdd5fb3c04(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64640U)));
    return target(self, p0);
}

// RVA 0x64640; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_0b6d30aa27220fcb(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64640U)));
    return target(self, p0);
}

// RVA 0x64714; ?IncrementStrongReference@StrongReference@Details@WRL@Microsoft@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t StrongReference_IncrementStrongReference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64714U)));
    return target(self);
}

// RVA 0x64720; ?IndexOf@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_4cfda49a1a48ee49(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64720U)));
    return target(self, p0, p1, p2);
}

// RVA 0x647A0; ?IndexOf@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_dae2db0b86807184(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x647A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x648F0; ?IndexOfInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJPEAPEAUHSTRING__@@IPEAU6@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_21614c72dae31d0d(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x648F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6498C; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6498CU)));
    return target(p0, p1);
}

// RVA 0x649C0; ?InsertAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_7dd0d941c0c4596f(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649C0U)));
    return target(self, p0, p1);
}

// RVA 0x649D0; ?InsertAtInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJIPEAUHSTRING__@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_2e3ae0de7e729326(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64B78; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3b44979b2af2c3a2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B78U)));
    return target(self);
}

// RVA 0x64B78; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_e86b72d10a3b2024(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B78U)));
    return target(self);
}

// RVA 0x64B78; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_b2ca1568200002da(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B78U)));
    return target(self);
}

// RVA 0x64B88; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_0afe0e2bfcbd08aa(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B88U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationMo_a35547056b86afd6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationMod_6ee8036e7e2dbe6d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IAsyncInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Private__IComponentStatics2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtend_ad99bf85fa561ab2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64B98; ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__08dba93bcfb7c8ae(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B98U)));
    return target(self);
}

// RVA 0x64BC4; ?InternalRelease@?$ComPtr@V?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__SimpleVectorIterator_s_1c83fcbe9eadd266(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BC4U)));
    return target(self);
}

// RVA 0x64BE8; ?InternalRelease@?$ComPtr@V?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__SimpleVectorView_struc_c33156d5fc6906f5(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BE8U)));
    return target(self);
}

// RVA 0x64C60; ?Make@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@SAJPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@2345@PEAPEAV12345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__8316ea8ef6ebb697(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C60U)));
    return target(p0, p1);
}

// RVA 0x64D10; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x64D70; ?MoveNext@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__81202cfb21d8ad55(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D70U)));
    return target(self, p0);
}

// RVA 0x64DC0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_eaeb2e489e3f69bd(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64DC0U)));
    return target(self, p0, p1);
}

// RVA 0x64DC0; ?QueryInterface@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__bfdabff55911c98a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64DC0U)));
    return target(self, p0, p1);
}

// RVA 0x64DD0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_1f400f8db545be9e(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64DD0U)));
    return target(self, p0, p1);
}

// RVA 0x64DD0; ?QueryInterface@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_ce03f0c4e1e04ab4(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64DD0U)));
    return target(self, p0, p1);
}

// RVA 0x64E70; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_d46db1db024e81e5(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64E70U)));
    return target(self, p0, p1);
}

// RVA 0x64E70; ?QueryInterface@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_68a712cb0e1f42eb(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64E70U)));
    return target(self, p0, p1);
}

// RVA 0x64F10; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_fa1419795a63b0d0(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F10U)));
    return target(self, p0, p1);
}

// RVA 0x64F20; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ab1de9b8d543314a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F20U)));
    return target(self, p0, p1);
}

// RVA 0x64F30; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_71c5e446dfd094f8(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F30U)));
    return target(self, p0, p1);
}

// RVA 0x64F40; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_ba28ea19bc73fb68(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F40U)));
    return target(self, p0, p1);
}

// RVA 0x65010; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_5dfb27a157366b6b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65010U)));
    return target(self);
}

// RVA 0x650A0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_3c48861f728eef2a(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650A0U)));
    return target(self);
}

// RVA 0x65130; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_55b63ba9b53a3a83(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65130U)));
    return target(self);
}

// RVA 0x651C0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_699a08daf6e74ed4(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651C0U)));
    return target(self);
}

// RVA 0x651C0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_d62c5d7b3e08bce6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651C0U)));
    return target(self);
}

// RVA 0x651C0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ac5227fe2a1da7ec(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651C0U)));
    return target(self);
}

// RVA 0x65220; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_4c0a0cebc960047c(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65220U)));
    return target(self);
}

// RVA 0x65280; ?Release@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__06dcc45d26238226(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65280U)));
    return target(self);
}

// RVA 0x65290; ?Release@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_271a58efbfb195f1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65290U)));
    return target(self);
}

// RVA 0x652A0; ?Release@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_0cffc00bdfb57298(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652A0U)));
    return target(self);
}

// RVA 0x652B0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652B0U)));
    return target(self, p0);
}

// RVA 0x652E0; ?RemoveAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_0e9bbe32f4512d02(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652E0U)));
    return target(self, p0);
}

// RVA 0x652F0; ?RemoveAtEnd@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_d1ab3966b4a3cc2f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652F0U)));
    return target(self);
}

// RVA 0x65300; ?RemoveAtInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_369971180de9e92f(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65300U)));
    return target(self, p0, p1);
}

// RVA 0x65470; ?ReplaceAll@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVector_impl_struct_HSTRING_____1__ReplaceAll(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65470U)));
    return target(self, p0, p1);
}

// RVA 0x65480; ?ReplaceAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_296176af6aee4824(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65480U)));
    return target(self, p0, p1);
}

// RVA 0x655D4; ?ResizeStorage@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_e8f9f21fe6781790(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655D4U)));
    return target(self, p0);
}

// RVA 0x65660; ?Resolve@WeakReferenceImpl@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAUIInspectable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WeakReferenceImpl_Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65660U)));
    return target(self, p0, p1);
}

// RVA 0x656C0; ?RunningInAppContainer@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_RunningInAppContainer() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x656C0U)));
    return target();
}

// RVA 0x65710; ?SetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_5459466874bfa2d4(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65710U)));
    return target(self, p0, p1);
}

// RVA 0x65860; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x658D4; ?_EraseAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAXPEAPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
inline void Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_10958395be5adff5(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x658D4U)));
    target(self, p0, p1);
}

// RVA 0x6590C; ?_Free@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@CAXPEAPEAUHSTRING__@@I@Z; PDB internal.
inline void Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_15093b65b108ad92(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6590CU)));
    target(p0, p1);
}

// RVA 0x65970; ?get_Current@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__87e65b0b35d53515(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65970U)));
    return target(self, p0);
}

// RVA 0x659C0; ?get_HasCurrent@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__c51100e3cafe43cd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659C0U)));
    return target(self, p0);
}

// RVA 0x65A30; ?get_Size@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_4bc3709ab3e8e38c(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A30U)));
    return target(self, p0);
}

// RVA 0x65AD0; ?get_Size@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_a2a937f7de4d492f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65AD0U)));
    return target(self, p0);
}

// RVA 0x65C98; ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAcProcessCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C98U)));
    target(p0);
}

// RVA 0x65D34; ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAppContainerCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D34U)));
    target(p0);
}

// RVA 0x65DD0; ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogAttributeListGenerationError(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65DD0U)));
    target(p0, p1);
}

// RVA 0x65E7C; ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z; PDB internal.
inline void TelemetryHelper_LogContainerNotFoundError(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65E7CU)));
    target(p0);
}

// RVA 0x65F08; ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolatedProcessSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65F08U)));
    target();
}

// RVA 0x65F88; ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65F88U)));
    target();
}

// RVA 0x66008; ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogCreateNormalProcessError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66008U)));
    target(p0);
}

// RVA 0x660A4; ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogDeleteContainerError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x660A4U)));
    target(p0);
}

// RVA 0x66140; ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogDeleteIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66140U)));
    target();
}

// RVA 0x661C0; ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogIsolatedProcessTokenCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x661C0U)));
    target(p0, p1);
}

// RVA 0x6626C; ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6626CU)));
    target(p0, p1);
}

// RVA 0x66318; ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRestrictedAppContainerCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66318U)));
    target(p0, p1);
}

// RVA 0x663C4; ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogUiRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663C4U)));
    target(p0, p1);
}

// RVA 0x66470; ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogUnknownParsingError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66470U)));
    target(p0);
}

// RVA 0x66DC0; ?IsTextChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTextChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DC0U)));
    return target(p0);
}

// RVA 0x66DFC; ?IsValidChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DFCU)));
    return target(p0);
}

// RVA 0x66E40; ?IsValidFirstIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidFirstIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E40U)));
    return target(p0);
}

// RVA 0x66E74; ?IsValidIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E74U)));
    return target(p0);
}

// RVA 0x66EB0; ?IsWhitespace@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWhitespace(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66EB0U)));
    return target(p0);
}

// RVA 0x66ED8; ?abandonCur@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_abandonCur(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66ED8U)));
    target(self);
}

// RVA 0x66F1C; ?construct@XmlInputBuffer@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F1CU)));
    return target();
}

// RVA 0x66FAC; ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_construct(void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66FACU)));
    return target(p0, p1, p2);
}

// RVA 0x67098; ?eat@XmlInputBuffer@@QEAAXK@Z; PDB internal.
inline void XmlInputBuffer_eat(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67098U)));
    target(self, p0);
}

// RVA 0x670D8; ?eatString@XmlInputBuffer@@QEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_eatString(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670D8U)));
    return target(self);
}

// RVA 0x6717C; ?eatWhitespace@XmlInputBuffer@@QEAAXXZ; PDB internal.
inline void XmlInputBuffer_eatWhitespace(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6717CU)));
    target(self);
}

// RVA 0x671F0; ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x671F0U)));
    return target(p0, p1);
}

// RVA 0x67790; ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67790U)));
    return target(p0, p1);
}

// RVA 0x6798C; ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6798CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x67B90; ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B90U)));
    return target(p0, p1);
}

// RVA 0x67FBC; ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67FBCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x686CC; ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x686CCU)));
    return target(p0, p1);
}

// RVA 0x68874; ?popMode@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_popMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68874U)));
    target(self);
}

// RVA 0x688F4; ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlInputBuffer_postBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x688F4U)));
    return target(self, p0, p1);
}

// RVA 0x68A3C; ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlStreamProcessor_processBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A3CU)));
    return target(self, p0, p1);
}

// RVA 0x68BF0; ?reportError@XmlParserState@@QEAAXPEBG@Z; PDB internal.
inline void XmlParserState_reportError(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68BF0U)));
    target(self, p0);
}

// RVA 0x68C0C; ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_retrieveDocument(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C0CU)));
    return target(self);
}

// RVA 0x68CA8; ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z; PDB internal.
inline void XmlParserState_setCur(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68CA8U)));
    target(self, p0);
}

// RVA 0x69110; ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69110U)));
    return target(self, p0);
}

// RVA 0x69120; ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69120U)));
    return target(self, p0);
}

// RVA 0x69130; ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69130U)));
    return target(self, p0);
}

// RVA 0x69240; ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69240U)));
    return target(self, p0);
}

// RVA 0x6929C; ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6929CU)));
    return target(self, p0);
}

// RVA 0x69310; ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNodeSet(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69310U)));
    return target(self, p0);
}

// RVA 0x693AC; ?append@XmlListNode@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlListNode_append(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x693ACU)));
    return target(self, p0);
}

// RVA 0x693C8; ?construct@XmlDocument@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x693C8U)));
    return target();
}

// RVA 0x6945C; ?construct@XmlTagPair@@SAPEAV1@PEAG@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_construct(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6945CU)));
    return target(p0);
}

// RVA 0x69500; ?deleteList@XmlListNode@@QEAAXXZ; PDB internal.
inline void XmlListNode_deleteList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69500U)));
    target(self);
}

// RVA 0x69544; ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorNext(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69544U)));
    return target(self, p0);
}

// RVA 0x69570; ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69570U)));
    return target(self, p0);
}

// RVA 0x69600; ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69600U)));
    return target(self, p0);
}

// RVA 0x69670; ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69670U)));
    return target(self, p0);
}

// RVA 0x696D0; ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x696D0U)));
    return target(self, p0);
}

// RVA 0x69760; ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69760U)));
    return target(self, p0);
}

// RVA 0x69900; ?output@XmlText@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69900U)));
    return target(self, p0);
}

// RVA 0x69920; ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlAttr_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69920U)));
    return target(self);
}

// RVA 0x699D0; ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlComment_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x699D0U)));
    return target(self);
}

// RVA 0x69A40; ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69A40U)));
    return target(self);
}

// RVA 0x69A50; ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlProcInst_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69A50U)));
    return target(self);
}

// RVA 0x69B00; ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69B00U)));
    return target(self);
}

// RVA 0x69B50; ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlText_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69B50U)));
    return target(self);
}

// RVA 0x69BC0; ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlAttr_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69BC0U)));
    return target(self, p0);
}

// RVA 0x69CB0; ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlComment_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CB0U)));
    return target(self, p0);
}

// RVA 0x69D40; ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlDocument_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D40U)));
    return target(self, p0);
}

// RVA 0x69DD0; ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69DD0U)));
    return target(self, p0);
}

// RVA 0x69ED0; ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlProcInst_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69ED0U)));
    return target(self, p0);
}

// RVA 0x69FC0; ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69FC0U)));
    return target(self, p0);
}

// RVA 0x6A0D0; ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlText_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A0D0U)));
    return target(self, p0);
}

// RVA 0x6A160; ?release@ObjBase@@UEAAXXZ; PDB internal.
inline void ObjBase_release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A160U)));
    target(self);
}

} // namespace windissect_calls

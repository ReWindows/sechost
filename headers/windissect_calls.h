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
if (live_timestamp != 326949413U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "2fa58e109f3ddb238cb5305289f96e70bab3813f1cd3d950d532ee2d522aaa11"; }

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

// RVA 0x84A8; ?wil_details_StagingConfig_AreAnyFeaturesConfigured@@YAHPEAUwil_details_StagingConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_AreAnyFeaturesConfigured(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84A8U)));
    return target(p0);
}

// RVA 0x84F8; ?wil_details_StagingConfig_QueryFeatureState@@YAHPEAUwil_details_StagingConfig@@PEAUwil_FeatureState@@IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_QueryFeatureState(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x9CA4; ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtQueryWnfStateData(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA764; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA764U)));
    return target();
}

// RVA 0xAF04; ?ScQueryServiceConfigEx@@YAHPEAUSC_HANDLE__@@KPEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScQueryServiceConfigEx(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF04U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xBB6C; ?ScProcessServiceHandleClose@@YAKPEAPEAUSC_HANDLE__@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScProcessServiceHandleClose(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB6CU)));
    return target(p0, p1);
}

// RVA 0xBBE8; ?ScCloseNotifyServiceStatusChangeLight@@YAXPEAUSC_HANDLE__@@@Z; PDB internal.
inline void global_ScCloseNotifyServiceStatusChangeLight(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBE8U)));
    target(p0);
}

// RVA 0xBD30; ?ScSQMServiceList@@YAXPEBGK@Z; PDB internal.
inline void global_ScSQMServiceList(const void* p0, std::uint32_t p1) {
    using Fn = void (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD30U)));
    target(p0, p1);
}

// RVA 0xBE84; ?ScWaitForStart@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScWaitForStart() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBE84U)));
    return target();
}

// RVA 0xC54C; ?ScFreeTriggerInfo@@YAXPEAPEAU_SERVICE_TRIGGER_INFO@@@Z; PDB internal.
inline void global_ScFreeTriggerInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC54CU)));
    target(p0);
}

// RVA 0xC608; ?ScCopyTriggerInfo@@YAKPEAU_SERVICE_TRIGGER_INFO@@PEAEKPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCopyTriggerInfo(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC608U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD160; ?EtwpCacheMaxLogger@@YAXXZ; PDB internal.
inline void global_EtwpCacheMaxLogger() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD160U)));
    target();
}

// RVA 0xD200; ?EtwpValidateTraceProperties@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAKPEAPEAU_EVENT_FILTER_DESCRIPTOR@@1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateTraceProperties(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD200U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD290; ?EtwpQueryLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD290U)));
    return target(p0, p1, p2);
}

// RVA 0xD57C; ?EtwpBuildEventTable@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTable(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD57CU)));
    return target(p0);
}

// RVA 0xD71C; ?EtwpHeapPush@@YAXPEAU_TRACE_STREAM_HEAP@@PEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpHeapPush(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD71CU)));
    target(p0, p1);
}

// RVA 0xD7C4; ?EtwpInsertBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpInsertBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD7C4U)));
    target(p0, p1);
}

// RVA 0xD840; ?EtwpGetNextEvent@@YAEPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAKPEAU_ETW_EVENT_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetNextEvent(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint8_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD840U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xE510; ?EtwpAddBufferToStream@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpAddBufferToStream(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE510U)));
    target(p0, p1);
}

// RVA 0xE804; ?EtwpHeapResortFromTop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapResortFromTop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE804U)));
    target(p0);
}

// RVA 0xE9F4; ?EtwpGetComparableEventTimeStamp@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
inline void global_EtwpGetComparableEventTimeStamp(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE9F4U)));
    target(p0, p1, p2);
}

// RVA 0xEB44; ?EtwpUpdateStreamQpcDelta@@YAXPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
inline void global_EtwpUpdateStreamQpcDelta(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEB44U)));
    target(p0);
}

// RVA 0xEB7C; ?EtwpFreeBuffer@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpFreeBuffer(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEB7CU)));
    target(p0, p1);
}

// RVA 0xEBEC; ?EtwpUpdateBufferEntryQpcDelta@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpUpdateBufferEntryQpcDelta(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEBECU)));
    target(p0, p1);
}

// RVA 0xEC28; ?EtwpIsQpcDeltaEvent@@YAEPEAU_EVENT_RECORD@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpIsQpcDeltaEvent(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC28U)));
    return target(p0);
}

// RVA 0xEC40; ?EtwpAdvanceToNewEventEx@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEventEx(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC40U)));
    return target(p0);
}

// RVA 0xEF40; ?EtwpGetNextBuffer@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetNextBuffer(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEF40U)));
    return target(p0);
}

// RVA 0xF0C0; ?EtwpLookupNextBufferIndex@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpLookupNextBufferIndex(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF0C0U)));
    return target(p0);
}

// RVA 0xF324; ?EtwpValidateBuffer@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpValidateBuffer(void* p0, void* p1) {
    using Fn = std::uint8_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF324U)));
    return target(p0, p1);
}

// RVA 0xF354; ?EtwpDoBufferCallback@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDoBufferCallback(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF354U)));
    return target(p0, p1);
}

// RVA 0xF5B0; ?EtwpAdvanceToNewEvent@@YAKPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAdvanceToNewEvent(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF5B0U)));
    return target(p0);
}

// RVA 0xFBD0; ?EtwpGetCurrentBuffer@@YAPEAU_WMI_BUFFER_HEADER@@PEAU_TRACELOG_CONTEXT@@PEAU_TRACE_BUFFER_LIST_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCurrentBuffer(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFBD0U)));
    return target(p0, p1);
}

// RVA 0x100C4; ?EtwpGetEventSequence@@YAEPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpGetEventSequence(void* p0, void* p1, void* p2) {
    using Fn = std::uint8_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x100C4U)));
    return target(p0, p1, p2);
}

// RVA 0x100E4; ?EtwpHeapPop@@YAXPEAU_TRACE_STREAM_HEAP@@@Z; PDB internal.
inline void global_EtwpHeapPop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x100E4U)));
    target(p0);
}

// RVA 0x10110; ?ETL_VER_LESS_THAN_1_3@@YAEPEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_ETL_VER_LESS_THAN_1_3(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10110U)));
    return target(p0);
}

// RVA 0x10128; ?ScNotifyServiceStatusChangeLight@@YAKPEAUSC_HANDLE__@@KPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChangeLight(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10128U)));
    return target(p0, p1, p2);
}

// RVA 0x10324; ?ScNotifyServiceStatusChange@@YAKPEAUSC_HANDLE__@@HKPEAU_SERVICE_NOTIFY_2W@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyServiceStatusChange(void* p0, std::int32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10324U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x10514; ?ScGetClientProcessIdentifier@@YAKPEAUSC_HANDLE__@@PEAT_USERVICE_NOTIFY_CLIENT_IDENTIFIERS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetClientProcessIdentifier(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10514U)));
    return target(p0, p1, p2);
}

// RVA 0x10600; ?ScClientBindToServer@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServer(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10600U)));
    return target(p0, p1);
}

// RVA 0x10954; ?EtwpSetupRealTimeContext@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetupRealTimeContext(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10954U)));
    return target(p0);
}

// RVA 0x10C48; ?ScOpenServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScOpenServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10C48U)));
    return target(p0);
}

// RVA 0x10D90; ?ScDispatcherLoop@@YAXPEAPEAX@Z; PDB internal.
inline void global_ScDispatcherLoop(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10D90U)));
    target(p0);
}

// RVA 0x11640; ?ScGetDispatchEntry@@YAKPEAPEAU_INTERNAL_DISPATCH_ENTRY@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetDispatchEntry(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11640U)));
    return target(p0, p1);
}

// RVA 0x117A8; ?ScAdjustSidState@@YAKPEAU_INTERNAL_DISPATCH_ENTRY@@HPEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustSidState(void* p0, std::int32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x117A8U)));
    return target(p0, p1, p2);
}

// RVA 0x11A48; ?ScCheckServiceSids@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCheckServiceSids() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A48U)));
    return target();
}

// RVA 0x11C68; ?ScCreateDispatchTableW@@YAKPEBU_SERVICE_TABLE_ENTRYW@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableW(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11C68U)));
    return target(p0, p1);
}

// RVA 0x11DD8; ?ScReadServiceAliasFromRegistry@@YAKPEAUHKEY__@@PEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScReadServiceAliasFromRegistry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11DD8U)));
    return target(p0, p1, p2);
}

// RVA 0x123EC; ?EtwpStopLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStopLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x123ECU)));
    return target(p0, p1, p2);
}

// RVA 0x125BC; ?EtwpProcessLogHeader@@YAKPEAPEAU_TRACELOG_CONTEXT@@KE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpProcessLogHeader(void* p0, std::uint32_t p1, std::uint8_t p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x125BCU)));
    return target(p0, p1, p2);
}

// RVA 0x1308C; ?EtwpMapEventToEventTrace@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_EVENT_TRACE@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventTrace(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1308CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x132F0; ?EtwpCalculateCurrentTime@@YAXPEAT_LARGE_INTEGER@@0PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateCurrentTime(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x132F0U)));
    target(p0, p1, p2);
}

// RVA 0x13324; ?EtwpPacketToGuid@@YAPEBU_GUID@@PEAU_WMI_TRACE_PACKET@@@Z; PDB internal.
[[nodiscard]] inline const void* global_EtwpPacketToGuid(void* p0) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13324U)));
    return target(p0);
}

// RVA 0x13350; ?ScCloseServiceChannelHandle@@YAKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCloseServiceChannelHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13350U)));
    return target(p0);
}

// RVA 0x1338C; ?EtwpStartLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpStartLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1338CU)));
    return target(p0, p1, p2);
}

// RVA 0x13478; ?EtwpCopyFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyFlagExtensions(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13478U)));
    return target(p0, p1, p2);
}

// RVA 0x13494; ?EtwpCopyPropertiesToInfo@@YAXPEAU_EVENT_TRACE_PROPERTIES@@PEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpCopyPropertiesToInfo(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13494U)));
    target(p0, p1);
}

// RVA 0x1352C; ?EtwpCheckFlagExtensions@@YAKPEAU_EVENT_TRACE_PROPERTIES@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckFlagExtensions(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1352CU)));
    return target(p0, p1);
}

// RVA 0x1355C; ?EtwpValidateLogFileMode@@YAKPEAU_EVENT_TRACE_PROPERTIES@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateLogFileMode(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1355CU)));
    return target(p0, p1);
}

// RVA 0x13638; ?EtwpCopyInfoToProperties@@YAXPEAU_WMI_LOGGER_INFORMATION@@PEAU_EVENT_TRACE_PROPERTIES@@@Z; PDB internal.
inline void global_EtwpCopyInfoToProperties(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13638U)));
    target(p0, p1);
}

// RVA 0x136DC; ?EtwpCheckForEnoughFreeSpace@@YAKPEBGKKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCheckForEnoughFreeSpace(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x136DCU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x13984; ?EtwpCalculateTimeMultipler@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCalculateTimeMultipler(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13984U)));
    target(p0);
}

// RVA 0x139C4; ?EtwpCalculateMaxStreams@@YAKKPEAPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCalculateMaxStreams(std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x139C4U)));
    return target(p0, p1);
}

// RVA 0x13A84; ?EtwpHeapCreate@@YAPEAU_TRACE_STREAM_HEAP@@K@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpHeapCreate(std::uint32_t p0) {
    using Fn = void* (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13A84U)));
    return target(p0);
}

// RVA 0x13AB0; ?ScLowerThreadPriorityAndResume@@YAKPEAXPEAU_INTERNAL_DISPATCH_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScLowerThreadPriorityAndResume(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13AB0U)));
    return target(p0, p1);
}

// RVA 0x14060; ?EtwpCopyLogfileInfo@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_EVENT_TRACE_LOGFILEW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpCopyLogfileInfo(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14060U)));
    return target(p0, p1);
}

// RVA 0x141F8; ?EtwpAllocateTraceHandle@@YAPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpAllocateTraceHandle(std::uint8_t p0) {
    using Fn = void* (*)(std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x141F8U)));
    return target(p0);
}

// RVA 0x1431C; ?EtwpQueryMaximumProcessors@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpQueryMaximumProcessors() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1431CU)));
    return target();
}

// RVA 0x14364; ?EtwpGenerateLogHeaderForRealtime@@YAKPEAGPEAU_TRACE_LOGFILE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateLogHeaderForRealtime(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14364U)));
    return target(p0, p1, p2);
}

// RVA 0x14558; ?EtwpGetTimeZoneInformation@@YAJPEAU_TIME_ZONE_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpGetTimeZoneInformation(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14558U)));
    return target(p0);
}

// RVA 0x146C0; ?EtwpFreeTraceContextWithLock@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpFreeTraceContextWithLock(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x146C0U)));
    target(p0);
}

// RVA 0x14788; ?EtwpCleanupTraceLog@@YAXPEAU_TRACELOG_CONTEXT@@E@Z; PDB internal.
inline void global_EtwpCleanupTraceLog(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14788U)));
    target(p0, p1);
}

// RVA 0x14908; ?_ClearList@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_6ff6b228e1326320(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14908U)));
    target(self);
}

// RVA 0x14930; ?EtwpCleanupStreamList@@YAXPEAU_LIST_ENTRY@@@Z; PDB internal.
inline void global_EtwpCleanupStreamList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14930U)));
    target(p0);
}

// RVA 0x14B20; ?EtwpMapEventToEventRecord@@YAKPEAU_TRACELOG_CONTEXT@@PEAXPEAU_ETW_EVENT_INFO@@KPEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpMapEventToEventRecord(void* p0, void* p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14B20U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x16F38; ?Release@DeviceCapabilitySids@@SAXXZ; PDB internal.
inline void DeviceCapabilitySids_Release() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16F38U)));
    target();
}

// RVA 0x16FFC; ?Release@MitigationOptionNames@@SAXXZ; PDB internal.
inline void MitigationOptionNames_Release() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FFCU)));
    target();
}

// RVA 0x18080; ?wil_details_ModifyFeatureData@@YAHPEATwil_details_FeaturePropertyCache@@P6AH0PEAX@Z1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_ModifyFeatureData(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18080U)));
    return target(p0, p1, p2);
}

// RVA 0x18100; ?ScInitOnceSQMServiceList@@YAKPEAT_RTL_RUN_ONCE@@PEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitOnceSQMServiceList(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18100U)));
    return target(p0, p1, p2);
}

// RVA 0x187A0; ?wil_details_SetPropertyFlagCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyFlagCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187A0U)));
    return target(p0, p1);
}

// RVA 0x18A80; ?wil_details_SetEnabledAndHasNotificationStateCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetEnabledAndHasNotificationStateCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18A80U)));
    return target(p0, p1);
}

// RVA 0x19750; ?ScAdjustServiceMainThreadPriority@@YAKPEAUSC_HANDLE__@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScAdjustServiceMainThreadPriority(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19750U)));
    return target(p0);
}

// RVA 0x1983C; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1983CU)));
    target(p0);
}

// RVA 0x1983C; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1983CU)));
    target(p0);
}

// RVA 0x1983C; ?MemoryFree@@YAXPEAX@Z; PDB internal.
inline void global_MemoryFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1983CU)));
    target(p0);
}

// RVA 0x1983C; ?free@XWinRT@@YAXPEAX@Z; PDB internal.
inline void XWinRT_free(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1983CU)));
    target(self, p0);
}

// RVA 0x19868; ?EtwpAddFileStream@@YAKPEAU_TRACE_STREAM_HEAP@@PEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpAddFileStream(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19868U)));
    return target(p0, p1);
}

// RVA 0x19B74; ?EtwpFixupLoggerStrings@@YAXPEAU_WMI_LOGGER_INFORMATION@@@Z; PDB internal.
inline void global_EtwpFixupLoggerStrings(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19B74U)));
    target(p0);
}

// RVA 0x19BD0; ?ScNotifyServiceStatusChangeApc@@YAXPEAX00@Z; PDB internal.
inline void global_ScNotifyServiceStatusChangeApc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19BD0U)));
    target(p0, p1, p2);
}

// RVA 0x19D00; ?ScSvcctrlThreadA@@YAKPEAU_THREAD_STARTUP_PARMSA@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadA(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D00U)));
    return target(p0);
}

// RVA 0x19D00; ?ScSvcctrlThreadW@@YAKPEAU_THREAD_STARTUP_PARMSW@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScSvcctrlThreadW(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D00U)));
    return target(p0);
}

// RVA 0x1A280; ?EtwpGetLastBufferWithMarker@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGetLastBufferWithMarker(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A280U)));
    return target(p0);
}

// RVA 0x1A384; ?ScRemoveDispatchEntry@@YAKPEAUSC_HANDLE__@@PEAPEAX1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScRemoveDispatchEntry(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A384U)));
    return target(p0, p1, p2);
}

// RVA 0x1A4C4; ?EtwpFlushLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpFlushLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A4C4U)));
    return target(p0, p1, p2);
}

// RVA 0x1BAB0; ?EtwpDefaultEventCallback@@YAXPEAU_EVENT_TRACE@@@Z; PDB internal.
inline void global_EtwpDefaultEventCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAB0U)));
    target(p0);
}

// RVA 0x1BAC0; ?DrawTextExW@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAGHPEAUtagRECT@@IPEAUtagDRAWTEXTPARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DrawTextExW(void* self, void* p0, void* p1, std::int32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAC0; ?GdiGradientFill@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAU_TRIVERTEX@@KPEAXKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GdiGradientFill(void* self, void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAC0; ?GetMonitorInfoW@WARBIRD_DELAY_LOAD@@YAHPEAUHMONITOR__@@PEAUtagMONITORINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetMonitorInfoW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAC0; ?LogicalToPhysicalPointForPerMonitorDPI@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUtagPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_LogicalToPhysicalPointForPerMonitorDPI(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAC0; ?MonitorFromWindow@WARBIRD_DELAY_LOAD@@YAPEAUHMONITOR__@@PEAUHWND__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_MonitorFromWindow(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAC0; ?OffsetRect@WARBIRD_DELAY_LOAD@@YAHPEAUtagRECT@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_OffsetRect(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BAC0; ?RedrawWindow@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@PEAUHRGN__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_RedrawWindow(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BAC0; ?SetBkMode@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_SetBkMode(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAC0; ?addContents@XmlNode@@UEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0);
}

// RVA 0x1BAC0; ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNode_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0);
}

// RVA 0x1BAC0; ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self);
}

// RVA 0x1BAC0; ?getName@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self);
}

// RVA 0x1BAC0; ?getValue@XmlNode@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlNode_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self);
}

// RVA 0x1BAD0; ?MulDiv@WARBIRD_DELAY_LOAD@@YAHHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_MulDiv(void* self, std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BAF0; ?GetTrustLevel@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__790ceaf84fc53d53(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0);
}

// RVA 0x1BAF0; ?GetTrustLevel@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_7774ef9fe6184830(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0);
}

// RVA 0x1BAF0; ?GetTrustLevel@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_15621035d065e0ed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?getName@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?getName@XmlProcInst@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlProcInst_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?getName@XmlTagPair@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlTagPair_getName(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB10; ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_getContents(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB10U)));
    return target(self);
}

// RVA 0x1BB10; ?getValue@XmlAttr@@UEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* XmlAttr_getValue(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB10U)));
    return target(self);
}

// RVA 0x1BB20; ?getParent@XmlNode@@UEAAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlNode_getParent(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB20U)));
    return target(self);
}

// RVA 0x1BE0C; ?ScNotifyNdr@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScNotifyNdr() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE0CU)));
    return target();
}

// RVA 0x1BF08; ?ScMapRpcError@@YAKKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScMapRpcError(std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF08U)));
    return target(p0, p1);
}

// RVA 0x1BFBC; ?EtwpDecompressBufferInPlace@@YAKPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpDecompressBufferInPlace(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BFBCU)));
    return target(p0, p1);
}

// RVA 0x1C138; ?ScCreateDispatchTableA@@YAKPEBU_SERVICE_TABLE_ENTRYA@@PEAPEAU_INTERNAL_DISPATCH_TABLE@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScCreateDispatchTableA(const void* p0, void* p1) {
    using Fn = std::uint32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C138U)));
    return target(p0, p1);
}

// RVA 0x1C34C; ?ScConvertToUnicode@@YAHPEAPEAGPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScConvertToUnicode(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C34CU)));
    return target(p0, p1);
}

// RVA 0x1C4E8; ?EtwpDeliverDebugInfoEvents@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_WMI_BUFFER_HEADER@@@Z; PDB internal.
inline void global_EtwpDeliverDebugInfoEvents(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C4E8U)));
    target(p0, p1);
}

// RVA 0x1C564; ?EtwpDoEventCallbacks@@YAXPEAU_TRACELOG_CONTEXT@@PEAU_ETW_EVENT_INFO@@@Z; PDB internal.
inline void global_EtwpDoEventCallbacks(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C564U)));
    target(p0, p1);
}

// RVA 0x1EEE0; ?I_ScSetServiceBitsW@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAG@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsW(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EEE0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x204BC; ?Attach@?$SP@EV?$SP_MEM@E@@@@QEAAXPEAE@Z; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204BCU)));
    target(self, p0);
}

// RVA 0x204BC; ?Attach@?$SP@KV?$SP_MEM@K@@@@QEAAXPEAK@Z; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204BCU)));
    target(self, p0);
}

// RVA 0x204BC; ?Attach@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXPEAPEAG@Z; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204BCU)));
    target(self, p0);
}

// RVA 0x20514; ?Reset@?$SP@EV?$SP_MEM@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_MEM_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20514U)));
    target(self);
}

// RVA 0x20514; ?Reset@?$SP@GV?$SP_MEM@G@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short__class_SP_MEM_unsigned_short____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20514U)));
    target(self);
}

// RVA 0x20514; ?Reset@?$SP@KV?$SP_MEM@K@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_long__class_SP_MEM_unsigned_long____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20514U)));
    target(self);
}

// RVA 0x20514; ?Reset@?$SP@PEAGV?$SP_MEM@PEAG@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_short____class_SP_MEM_unsigned_short______Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20514U)));
    target(self);
}

// RVA 0x20578; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20578U)));
    return target(self, p0);
}

// RVA 0x205A0; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x205A0U)));
    return target(self, p0);
}

// RVA 0x4A960; ?wil_details_SetPropertyCacheOpportunityCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyCacheOpportunityCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A960U)));
    return target(p0, p1);
}

// RVA 0x4AA60; ?wil_details_SetPropertyCacheUsageCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetPropertyCacheUsageCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA60U)));
    return target(p0, p1);
}

// RVA 0x4B1F0; ?I_ScSetServiceBitsA@@YAHPEAUSERVICE_STATUS_HANDLE__@@KHHPEAD@Z; PE export.
[[nodiscard]] inline std::int32_t global_I_ScSetServiceBitsA(void* p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B1F0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4D320; ?ScCompareServiceTags@@YAHPEAXPEBX1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScCompareServiceTags(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D320U)));
    return target(p0, p1, p2);
}

// RVA 0x4D34C; ?ScGetServiceTagsReferencingModule@@YAKPEAGPEAKPEAPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetServiceTagsReferencingModule(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D34CU)));
    return target(p0, p1, p2);
}

// RVA 0x4D61C; ?ScClientBindToServerUsingTCP@@YAKPEAGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScClientBindToServerUsingTCP(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D61CU)));
    return target(p0, p1);
}

// RVA 0x4D8E0; ?ScInsertServerName@@YAXPEAXH@Z; PDB internal.
inline void global_ScInsertServerName(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8E0U)));
    target(p0, p1);
}

// RVA 0x4DA58; ?ScLookupServerName@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScLookupServerName(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA58U)));
    return target(p0);
}

// RVA 0x4DBEC; ?ScAddCreatedDeletedServiceNames@@YAXPEAU_SCC_NOTIFY_BLOCK@@PEAPEAGK@Z; PDB internal.
inline void global_ScAddCreatedDeletedServiceNames(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBECU)));
    target(p0, p1, p2);
}

// RVA 0x4DD44; ?ScAddRemoveCallbackPendingBlock@@YAHPEAU_SCC_NOTIFY_BLOCK@@PEAPEAU_SCC_PENDING_CALLBACK_BLOCK@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScAddRemoveCallbackPendingBlock(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DD44U)));
    return target(p0, p1, p2);
}

// RVA 0x4DE20; ?ScApcNotifyCallback@@YAXPEAX00@Z; PDB internal.
inline void global_ScApcNotifyCallback(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE20U)));
    target(p0, p1, p2);
}

// RVA 0x4DEB8; ?ScCleanupNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScCleanupNotifyList(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DEB8U)));
    target(p0);
}

// RVA 0x4DF50; ?ScCommonNotifyCallback@@YAXPEAU_SCC_NOTIFY_BLOCK@@@Z; PDB internal.
inline void global_ScCommonNotifyCallback(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF50U)));
    target(p0);
}

// RVA 0x4E140; ?ScGetNotifyList@@YAKPEAU_GUID@@PEAU_SCC_NOTIFY_BLOCK@@HPEAPEAU_SCC_SERVER_NOTIFY_LIST@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyList(void* p0, void* p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E140U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4E3AC; ?ScGetNotifyResults@@YAKPEAX0PEAPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyResults(void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3ACU)));
    return target(p0, p1, p2);
}

// RVA 0x4E530; ?ScGetNotifyThread@@YAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScGetNotifyThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E530U)));
    return target(p0);
}

// RVA 0x4E658; ?ScInitializeNotify@@YAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_ScInitializeNotify() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E658U)));
    return target();
}

// RVA 0x4E6BC; ?ScNotifyThreadCallback@@YAXPEAU_SC_RPC_NOTIFY_PARAMS_LIST@@PEAU_SCC_SERVER_NOTIFY_LIST@@@Z; PDB internal.
inline void global_ScNotifyThreadCallback(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6BCU)));
    target(p0, p1);
}

// RVA 0x4E878; ?ScRundownNotifyList@@YAXPEAU_SCC_SERVER_NOTIFY_LIST@@K@Z; PDB internal.
inline void global_ScRundownNotifyList(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E878U)));
    target(p0, p1);
}

// RVA 0x4EB90; ?EtwpCopyLogHeader@@YAXPEAU_TRACE_LOGFILE_HEADER@@PEAXKPEAPEAG@Z; PDB internal.
inline void global_EtwpCopyLogHeader(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB90U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4EDF4; ?EtwpGetCallbackRoutine@@YAPEAU_EVENT_TRACE_CALLBACK@@PEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGetCallbackRoutine(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EDF4U)));
    return target(p0);
}

// RVA 0x4F0A8; ?_InitBuckets@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAAXXZ; PDB internal.
inline void HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_486ea0db29f02bd8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0A8U)));
    target(self);
}

// RVA 0x4F17C; ?_Rehash@?$_HashTable@U_GUID@@U?$pair@$$CBU_GUID@@U1@@utl@@UEtwpGuidHash@@U?$equal_to@U_GUID@@@3@V?$allocator@U?$pair@$$CBU_GUID@@U1@@utl@@@3@$0A@@utl@@AEAA_NE@Z; PDB internal.
[[nodiscard]] inline bool HashTable_struct__GUID__struct_utl__pair_struct__GUID_const__struct__GUID___str_8e95d39c8dc869c2(void* self, std::uint8_t p0) {
    using Fn = bool (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F17CU)));
    return target(self, p0);
}

// RVA 0x4F624; ?EtwpValidateFilterDescriptors@@YAKEKKPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpValidateFilterDescriptors(std::uint8_t p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint8_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F624U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x51378; ?EtwpGenerateHeaderEventForRealtime@@YAKKPEAU_TRACE_LOGFILE_HEADER@@PEAPEAU_SYSTEM_TRACE_HEADER@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpGenerateHeaderEventForRealtime(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::uint32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51378U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x514D0; ?EtwpAddSystemExtendedItems@@YAXKPEAU_EVENT_RECORD@@PEAXPEAK@Z; PDB internal.
inline void global_EtwpAddSystemExtendedItems(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x514D0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x515A8; ?EtwpCleanupCompression@@YAXPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
inline void global_EtwpCleanupCompression(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x515A8U)));
    target(p0);
}

// RVA 0x515F0; ?EtwpDecompressStreamBuffer@@YAEPEAU_TRACE_STREAM_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint8_t global_EtwpDecompressStreamBuffer(void* p0) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x515F0U)));
    return target(p0);
}

// RVA 0x516EC; ?EtwpInitializeCompression@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpInitializeCompression(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x516ECU)));
    return target(p0);
}

// RVA 0x5175C; ?EtwpIncrementLoggerFile@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpIncrementLoggerFile(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5175CU)));
    return target(p0, p1, p2);
}

// RVA 0x517C0; ?EtwpUpdateLogger@@YAKPEAU_WMI_LOGGER_INFORMATION@@KPEAU_EVENT_FILTER_DESCRIPTOR@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpUpdateLogger(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x517C0U)));
    return target(p0, p1, p2);
}

// RVA 0x51824; ?EtwpChangePrivs@@YAKEPEAK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpChangePrivs(std::uint8_t p0, void* p1) {
    using Fn = std::uint32_t (*)(std::uint8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51824U)));
    return target(p0, p1);
}

// RVA 0x51978; ?EtwpGuidToString@@YAPEAGPEAGKPEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* global_EtwpGuidToString(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void* (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51978U)));
    return target(p0, p1, p2);
}

// RVA 0x51A28; ?EtwpSetOrAddAce@@YAKPEAU_GUID@@KPEAXKE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetOrAddAce(void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, std::uint8_t p4) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*, std::uint32_t, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51A28U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x51C80; ?EtwpSetWmiGuidSecurity@@YAKPEAGPEAU_ACL@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpSetWmiGuidSecurity(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51C80U)));
    return target(p0, p1, p2);
}

// RVA 0x51FFC; ?EtwpSysConfigRundown@@YAJKPEAU_PERFINFO_GROUPMASK@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EtwpSysConfigRundown(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51FFCU)));
    return target(p0, p1);
}

// RVA 0x52048; ?EtwpBuildEventTableCompressedBufferingMode@@YAKPEAU_TRACELOG_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_EtwpBuildEventTableCompressedBufferingMode(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52048U)));
    return target(p0);
}

// RVA 0x56264; ?Attach@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXPEAE@Z; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56264U)));
    target(self, p0);
}

// RVA 0x56290; ?BitBlt@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@HHHH0HHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_BitBlt(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6, std::int32_t p7, std::uint32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x56290; ?CreateCompatibleBitmap@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@HH@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateCompatibleBitmap(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?CreateCompatibleDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateCompatibleDC(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?CreateDIBSection@WARBIRD_DELAY_LOAD@@YAPEAUHBITMAP__@@PEAUHDC__@@PEBUtagBITMAPINFO@@IPEAPEAXPEAXK@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateDIBSection(void* self, void* p0, const void* p1, std::uint32_t p2, void* p3, void* p4, std::uint32_t p5) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x56290; ?CreateFontIndirectW@WARBIRD_DELAY_LOAD@@YAPEAUHFONT__@@PEBUtagLOGFONTW@@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateFontIndirectW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?CreateSolidBrush@WARBIRD_DELAY_LOAD@@YAPEAUHBRUSH__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_CreateSolidBrush(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?DeleteDC@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DeleteDC(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?DeleteObject@WARBIRD_DELAY_LOAD@@YAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_DeleteObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?EnumDisplaySettingsW@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_EnumDisplaySettingsW(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?FillRect@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEBUtagRECT@@PEAUHBRUSH__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_FillRect(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?GetCurrentObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@I@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetCurrentObject(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?GetDC@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDC(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?GetDCEx@WARBIRD_DELAY_LOAD@@YAPEAUHDC__@@PEAUHWND__@@PEAUHRGN__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDCEx(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?GetDIBits@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@PEAUHBITMAP__@@IIPEAXPEAUtagBITMAPINFO@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetDIBits(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x56290; ?GetDesktopWindow@WARBIRD_DELAY_LOAD@@YAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetDesktopWindow(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self);
}

// RVA 0x56290; ?GetDeviceCaps@WARBIRD_DELAY_LOAD@@YAHPEAUHDC__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetDeviceCaps(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?GetLocaleInfoEx@WARBIRD_DELAY_LOAD@@YAHPEBGKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetLocaleInfoEx(void* self, const void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56290; ?GetObjectW@WARBIRD_DELAY_LOAD@@YAHPEAXH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetObjectW(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?GetProcessWindowStation@WARBIRD_DELAY_LOAD@@YAPEAUHWINSTA__@@XZ; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetProcessWindowStation(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self);
}

// RVA 0x56290; ?GetStockObject@WARBIRD_DELAY_LOAD@@YAPEAXH@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetStockObject(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?GetSysColor@WARBIRD_DELAY_LOAD@@YAKH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_GetSysColor(void* self, std::int32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?GetSystemMetrics@WARBIRD_DELAY_LOAD@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetSystemMetrics(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?GetThreadDesktop@WARBIRD_DELAY_LOAD@@YAPEAUHDESK__@@K@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_GetThreadDesktop(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0);
}

// RVA 0x56290; ?GetUserObjectInformationW@WARBIRD_DELAY_LOAD@@YAHPEAXH0KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetUserObjectInformationW(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x56290; ?GetUserPreferredUILanguages@WARBIRD_DELAY_LOAD@@YAHKPEAKPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_GetUserPreferredUILanguages(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56290; ?InvalidateRect@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEBUtagRECT@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_InvalidateRect(void* self, void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56290; ?LCIDToLocaleName@WARBIRD_DELAY_LOAD@@YAHKPEAGHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_LCIDToLocaleName(void* self, std::uint32_t p0, void* p1, std::int32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56290; ?LocaleNameToLCID@WARBIRD_DELAY_LOAD@@YAKPEBGK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_LocaleNameToLCID(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?MultiByteToWideChar@WARBIRD_DELAY_LOAD@@YAHIKPEBDHPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_MultiByteToWideChar(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, std::int32_t p3, void* p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x56290; ?ReleaseDC@WARBIRD_DELAY_LOAD@@YAHPEAUHWND__@@PEAUHDC__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_ReleaseDC(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?SelectObject@WARBIRD_DELAY_LOAD@@YAPEAXPEAUHDC__@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* WARBIRD_DELAY_LOAD_SelectObject(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?SetTextColor@WARBIRD_DELAY_LOAD@@YAKPEAUHDC__@@K@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_SetTextColor(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?SleepEx@WARBIRD_DELAY_LOAD@@YAKKH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t WARBIRD_DELAY_LOAD_SleepEx(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1);
}

// RVA 0x56290; ?SystemParametersInfoW@WARBIRD_DELAY_LOAD@@YAHIIPEAXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t WARBIRD_DELAY_LOAD_SystemParametersInfoW(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x562AC; ?Reset@?$SH@PEAXVSH_HANDLE@@@@QEAAXXZ; PDB internal.
inline void SH_void____class_SH_HANDLE__Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x562ACU)));
    target(self);
}

// RVA 0x562D4; ?Reset@?$SP@EV?$SP_HLOCAL@E@@@@QEAAXXZ; PDB internal.
inline void SP_unsigned_char__class_SP_HLOCAL_unsigned_char____Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x562D4U)));
    target(self);
}

// RVA 0x57230; ?ParseEmbeddedIsolationManifest@@YAJPEBGPEAVIsolationConfig@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseEmbeddedIsolationManifest(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57230U)));
    return target(p0, p1, p2);
}

// RVA 0x57CA4; ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtUpdateWnfStateData(const void* p0, const void* p1, std::uint32_t p2, const void* p3, const void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(const void*, const void*, std::uint32_t, const void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57CA4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x57D40; ?wil_details_SetHasNotificationStateCallback@@YAHPEATwil_details_FeaturePropertyCache@@PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_SetHasNotificationStateCallback(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57D40U)));
    return target(p0, p1);
}

// RVA 0x57D70; ?wil_details_StagingConfigFeature_HasUniqueState@@YAHPEBUwil_details_StagingConfigFeature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfigFeature_HasUniqueState(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57D70U)));
    return target(p0);
}

// RVA 0x57DB0; ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_FireNotification(void* p0, std::uint32_t p1, std::uint16_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57DB0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5A0CC; ??4IsolationContainer@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* IsolationContainer_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A0CCU)));
    return target(self, p0);
}

// RVA 0x5A874; ?FreeSidArray@IsolationConfig@@SAXPEAU_SID_AND_ATTRIBUTES@@K@Z; PDB internal.
inline void IsolationConfig_FreeSidArray(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A874U)));
    target(p0, p1);
}

// RVA 0x5AC98; ?IsAllAppPackagesSid@Capability@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool Capability_IsAllAppPackagesSid(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AC98U)));
    return target(self);
}

// RVA 0x5D114; ?CppAbort@@YAXPEBD@Z; PDB internal.
inline void global_CppAbort(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D114U)));
    target(p0);
}

// RVA 0x5D270; ?ParseIsolationConfigCapabilityElement@@YAHPEAVXmlNode@@_NPEA_KPEAVCapability@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigCapabilityElement(void* p0, bool p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D270U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5D900; ?ParseIsolationConfigConsumesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigConsumesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D900U)));
    return target(p0, p1);
}

// RVA 0x5DC74; ?ParseIsolationConfigContainerElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DC74U)));
    return target(p0, p1);
}

// RVA 0x5E6A4; ?ParseIsolationConfigContainerGroupElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@PEBVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigContainerGroupElement(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6A4U)));
    return target(p0, p1, p2);
}

// RVA 0x5EF84; ?ParseIsolationConfigInterfaceElement@@YAHPEAVXmlNode@@_NPEAVInterface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigInterfaceElement(void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EF84U)));
    return target(p0, p1, p2);
}

// RVA 0x5F4A0; ?ParseIsolationConfigIsolationElement@@YAHPEAVXmlNode@@PEAVIsolationConfig@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigIsolationElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F4A0U)));
    return target(p0, p1);
}

// RVA 0x5F820; ?ParseIsolationConfigMitigationsElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigMitigationsElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F820U)));
    return target(p0, p1);
}

// RVA 0x5FA1C; ?ParseIsolationConfigOptionElement@@YAHPEAVXmlNode@@PEAVMitigationOptions@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigOptionElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA1CU)));
    return target(p0, p1);
}

// RVA 0x5FF40; ?ParseIsolationConfigProducesElement@@YAHPEAVXmlNode@@PEAVIsolationContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseIsolationConfigProducesElement(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF40U)));
    return target(p0, p1);
}

// RVA 0x60320; ??$?0PEAUHSTRING__@@@?$AutoValue@PEAUHSTRING__@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@@XWinRT@@QEAA@AEBQEAUHSTRING__@@PEAJ@Z; PDB internal.
inline void AutoValue_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__0a878847daa05db0(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60320U)));
    target(self, p0, p1);
}

// RVA 0x60400; ??$As@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@QEBAJV?$ComPtrRef@V?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@@Details@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__f1549eccb5bfecbb(const void* self, void* p0) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60400U)));
    return target(self, p0);
}

// RVA 0x60444; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$00@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_1__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_85f358a583355dc3(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60444U)));
    return target(p0, p1, p2);
}

// RVA 0x604EC; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_e924df1b72fc15b2(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x604ECU)));
    return target(p0, p1, p2);
}

// RVA 0x6059C; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_e2324f74751c73ba(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6059CU)));
    return target(p0, p1, p2);
}

// RVA 0x6064C; ??$AsIID@V?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@@?$RuntimeClassBaseT@$01@Details@WRL@Microsoft@@KAJPEAV?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@123@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassBaseT_2__AsIID_class_Microsoft__WRL__Details__RuntimeClassImpl_stru_990b1f8e36060072(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6064CU)));
    return target(p0, p1, p2);
}

// RVA 0x61348; ??$_Cleanup@I@Detail@Collections@Foundation@Windows@@YAXPEAPEAUHSTRING__@@I@Z; PDB internal.
inline void Detail__Cleanup_unsigned_int(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61348U)));
    target(self, p0, p1);
}

// RVA 0x61384; ??$_IteratorGetMany@U?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IIterator_impl@PEAUHSTRING__@@$00@123@IPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__IteratorGetMany_struct_Windows__Foundation__Collections__IIterator_impl_5027a027c26727c7(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61384U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61454; ??$_VectorGetMany@U?$IVectorView_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVectorView_impl@PEAUHSTRING__@@$00@123@IIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorGetMany_struct_Windows__Foundation__Collections__IVectorView_impl_aa12f3211315c774(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61454U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61454; ??$_VectorGetMany@U?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVector_impl@PEAUHSTRING__@@$00@123@IIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorGetMany_struct_Windows__Foundation__Collections__IVector_impl_str_9e5d573d7d0a5e83(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61454U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61534; ??$_VectorReplaceAll@U?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@PEAUHSTRING__@@@Detail@Collections@Foundation@Windows@@YAJPEAU?$IVector_impl@PEAUHSTRING__@@$00@123@IPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Detail__VectorReplaceAll_struct_Windows__Foundation__Collections__IVector_impl__6acdd344e2363205(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61534U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62038; ?AddOne@HStringReference@Wrappers@WRL@Microsoft@@CAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t HStringReference_AddOne(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62038U)));
    return target(p0);
}

// RVA 0x62070; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_cc807d7a851d40b6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62070U)));
    return target(self);
}

// RVA 0x62070; ?AddRef@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__b63505ade54f6c91(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62070U)));
    return target(self);
}

// RVA 0x620C0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_b6fb308013c1fc2d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620C0U)));
    return target(self);
}

// RVA 0x620C0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_54339a9e3f08b72e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620C0U)));
    return target(self);
}

// RVA 0x620C0; ?AddRef@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_ac1933bd42a98588(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620C0U)));
    return target(self);
}

// RVA 0x620C0; ?AddRef@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_236bc74a4151f62f(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620C0U)));
    return target(self);
}

// RVA 0x62110; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_38f926c7aac73cf3(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62110U)));
    return target(self);
}

// RVA 0x62110; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_545e999466769551(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62110U)));
    return target(self);
}

// RVA 0x62110; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3edcef847cfff58b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62110U)));
    return target(self);
}

// RVA 0x62120; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_98df10fd705c9c9b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62120U)));
    return target(self);
}

// RVA 0x62130; ?Append@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_245ea4dac9265d4b(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62130U)));
    return target(self, p0);
}

// RVA 0x62144; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00UIWeakReferenceSource@@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_IWeakRe_3766228a1e666bee(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62144U)));
    return target(self, p0, p1, p2);
}

// RVA 0x621A0; ?Clear@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_54baa8499612e254(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x621A0U)));
    return target(self);
}

// RVA 0x62274; ?CreateAc@@YAJPEAU_ISOLATION_CONTAINER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62274U)));
    return target(p0);
}

// RVA 0x62328; ?CreateAcProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateAcProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62328U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x62484; ?CreateIsolatedProcessInternal@@YAJPEBG00PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessInternal(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62484U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x625B8; ?CreateIsolatedProcessToken@@YAJPEAU_ISOLATION_CONTAINER@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolatedProcessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x625B8U)));
    return target(p0, p1);
}

// RVA 0x6266C; ?CreateIsolationContainerInternal@@YAJPEBG0PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateIsolationContainerInternal(const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6266CU)));
    return target(p0, p1, p2);
}

// RVA 0x62700; ?CreateNormalProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateNormalProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62700U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x627D4; ?CreateRac@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRac(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627D4U)));
    return target(p0, p1);
}

// RVA 0x62BC8; ?CreateRacProcess@@YAJPEAU_ISOLATION_CONTAINER@@PEBGPEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRacProcess(void* p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62BC8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x62DBC; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62DBCU)));
    target(self, p0, p1, p2);
}

// RVA 0x62E04; ?CreateUiRacProcess@@YAJPEAUIRestrictedAppContainer@Core@ApplicationModel@Windows@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_ISO_PROCESS_CREATION_OPTIONS@@PEAU_PROCESS_INFORMATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateUiRacProcess(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62E04U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x63120; ?CreateWeakReference@Details@WRL@Microsoft@@YAPEAVWeakReferenceImpl@123@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline void* Details_CreateWeakReference(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63120U)));
    return target(self, p0);
}

// RVA 0x63160; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63160U)));
    return target(self, p0);
}

// RVA 0x63190; ?First@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_896acfa1c6734cd2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63190U)));
    return target(self, p0);
}

// RVA 0x631E0; ?First@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_f45fa579755e445f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x631E0U)));
    return target(self, p0);
}

// RVA 0x6325C; ?GenerateStringCapabilityVector@@YAJPEAU_ISOLATION_CONTAINER@@AEAV?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateStringCapabilityVector(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6325CU)));
    return target(p0, p1);
}

// RVA 0x63338; ?GenerateThreadProcAttributeList@@YAJPEAU_ISOLATION_CONTAINER@@PEAU_ISO_ISOLATION_OPTIONS@@PEAU_STARTUPINFOEXW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GenerateThreadProcAttributeList(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63338U)));
    return target(p0, p1, p2);
}

// RVA 0x63540; ?GetAt@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_7bb2c4f330d07bad(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63540U)));
    return target(self, p0, p1);
}

// RVA 0x635A0; ?GetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_5962ce14f29adbe8(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x635A0U)));
    return target(self, p0, p1);
}

// RVA 0x63650; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_88637b10331f0121(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63650U)));
    return target(self, p0, p1);
}

// RVA 0x63650; ?GetIids@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__7bc515d5fbab1304(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63650U)));
    return target(self, p0, p1);
}

// RVA 0x636C0; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_c5d13eabc4ac1b38(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636C0U)));
    return target(self, p0, p1);
}

// RVA 0x636C0; ?GetIids@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_8c0ff1f14c2a8f6e(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636C0U)));
    return target(self, p0, p1);
}

// RVA 0x63740; ?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_47b2bef3f83a23c9(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63740U)));
    return target(self, p0, p1);
}

// RVA 0x63740; ?GetIids@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_1da0969aeffc3637(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63740U)));
    return target(self, p0, p1);
}

// RVA 0x637C0; ?GetMany@?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IIterator_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x637D0; ?GetMany@?$IVectorView_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVectorView_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x637D0; ?GetMany@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVector_impl_struct_HSTRING_____1__GetMany(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x637E0; ?GetMany@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__6024e3b2062918b8(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63910; ?GetMany@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_acf61cbe958cb81f(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63910U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x639A0; ?GetMany@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_9c7413ce920e9282(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x639A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63B60; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63B60U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x63BC0; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_30d47f0d104fd04d(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63BC0U)));
    return target(self, p0);
}

// RVA 0x63BC0; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_e154fbf8ef0b6cc4(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63BC0U)));
    return target(self, p0);
}

// RVA 0x63BC0; ?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_a1a135d40dacd515(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63BC0U)));
    return target(self, p0);
}

// RVA 0x63BF0; ?GetRuntimeClassName@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__0d5815c97cf53570(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63BF0U)));
    return target(self, p0);
}

// RVA 0x63C10; ?GetRuntimeClassName@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_c0bac71644bb00bf(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C10U)));
    return target(self, p0);
}

// RVA 0x63C30; ?GetRuntimeClassName@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_48db2a6fcfaae6be(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C30U)));
    return target(self, p0);
}

// RVA 0x63C50; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_51a78a42711c6d1a(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C50U)));
    return target(self, p0);
}

// RVA 0x63C50; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_43d5706239b9742f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C50U)));
    return target(self, p0);
}

// RVA 0x63C50; ?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_06ff13fc7fe90da2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C50U)));
    return target(self, p0);
}

// RVA 0x63C80; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C80U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x63CE0; ?GetView@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IVectorView@PEAUHSTRING__@@@345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_7b56ae2c8a24fcd8(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63CE0U)));
    return target(self, p0);
}

// RVA 0x63DC0; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_e520d51e32faa3b3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63DC0U)));
    return target(self, p0);
}

// RVA 0x63EA0; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_170067fdd5fb3c04(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63EA0U)));
    return target(self, p0);
}

// RVA 0x63EA0; ?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_0b6d30aa27220fcb(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63EA0U)));
    return target(self, p0);
}

// RVA 0x63F74; ?IncrementStrongReference@StrongReference@Details@WRL@Microsoft@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t StrongReference_IncrementStrongReference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F74U)));
    return target(self);
}

// RVA 0x63F80; ?IndexOf@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_4cfda49a1a48ee49(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64000; ?IndexOf@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_dae2db0b86807184(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64000U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64150; ?IndexOfInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJPEAPEAUHSTRING__@@IPEAU6@PEAIPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_21614c72dae31d0d(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64150U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x641EC; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x641ECU)));
    return target(p0, p1);
}

// RVA 0x64220; ?InsertAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_7dd0d941c0c4596f(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64220U)));
    return target(self, p0, p1);
}

// RVA 0x64230; ?InsertAtInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJIPEAUHSTRING__@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_2e3ae0de7e729326(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64230U)));
    return target(self, p0, p1, p2);
}

// RVA 0x643D8; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_3b44979b2af2c3a2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643D8U)));
    return target(self);
}

// RVA 0x643D8; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_e86b72d10a3b2024(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643D8U)));
    return target(self);
}

// RVA 0x643D8; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_b2ca1568200002da(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643D8U)));
    return target(self);
}

// RVA 0x643E8; ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_0afe0e2bfcbd08aa(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643E8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@PEAVComponentActivationResultPrivate@Activation@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_class_Windows__ApplicationMo_a35547056b86afd6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@U?$IAsyncOperation@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IAsyncOperation_enum_Windows__ApplicationMod_6ee8036e7e2dbe6d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@U?$IIterable@PEAUHSTRING__@@@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_______InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIAsyncInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IAsyncInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIComponentStatics2@Private@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__Private__IComponentStatics2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UICoreApplication@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__ICoreApplication__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIExtendedExecutionForegroundSession@Foreground@ExtendedExecution@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__ExtendedExecution__Foreground__IExtend_ad99bf85fa561ab2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIRestrictedAppContainer@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainer__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerPrivate@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerPrivate__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerProcess@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerProcess__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIRestrictedAppContainerStatics@Core@ApplicationModel@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__ApplicationModel__Core__IRestrictedAppContainerStatics__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x643F8; ?InternalRelease@?$ComPtr@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING__08dba93bcfb7c8ae(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643F8U)));
    return target(self);
}

// RVA 0x64424; ?InternalRelease@?$ComPtr@V?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__SimpleVectorIterator_s_1c83fcbe9eadd266(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64424U)));
    return target(self);
}

// RVA 0x64448; ?InternalRelease@?$ComPtr@V?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_class_Windows__Foundation__Collections__Internal__SimpleVectorView_struc_c33156d5fc6906f5(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64448U)));
    return target(self);
}

// RVA 0x644C0; ?Make@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@SAJPEAV?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@2345@PEAPEAV12345@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__8316ea8ef6ebb697(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x644C0U)));
    return target(p0, p1);
}

// RVA 0x64570; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64570U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x645D0; ?MoveNext@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__81202cfb21d8ad55(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645D0U)));
    return target(self, p0);
}

// RVA 0x64620; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_eaeb2e489e3f69bd(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64620U)));
    return target(self, p0, p1);
}

// RVA 0x64620; ?QueryInterface@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__bfdabff55911c98a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64620U)));
    return target(self, p0, p1);
}

// RVA 0x64630; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_1f400f8db545be9e(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64630U)));
    return target(self, p0, p1);
}

// RVA 0x64630; ?QueryInterface@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_ce03f0c4e1e04ab4(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64630U)));
    return target(self, p0, p1);
}

// RVA 0x646D0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_d46db1db024e81e5(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x646D0U)));
    return target(self, p0, p1);
}

// RVA 0x646D0; ?QueryInterface@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_68a712cb0e1f42eb(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x646D0U)));
    return target(self, p0, p1);
}

// RVA 0x64770; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_fa1419795a63b0d0(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64770U)));
    return target(self, p0, p1);
}

// RVA 0x64780; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ab1de9b8d543314a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64780U)));
    return target(self, p0, p1);
}

// RVA 0x64790; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_71c5e446dfd094f8(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64790U)));
    return target(self, p0, p1);
}

// RVA 0x647A0; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_ba28ea19bc73fb68(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x647A0U)));
    return target(self, p0, p1);
}

// RVA 0x64870; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_5dfb27a157366b6b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64870U)));
    return target(self);
}

// RVA 0x64900; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_3c48861f728eef2a(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64900U)));
    return target(self);
}

// RVA 0x64990; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_1___1__1__0__struct_W_55b63ba9b53a3a83(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64990U)));
    return target(self);
}

// RVA 0x64A20; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_699a08daf6e74ed4(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A20U)));
    return target(self);
}

// RVA 0x64A20; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_d62c5d7b3e08bce6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A20U)));
    return target(self);
}

// RVA 0x64A20; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_W_ac5227fe2a1da7ec(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A20U)));
    return target(self);
}

// RVA 0x64A80; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_I_4c0a0cebc960047c(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A80U)));
    return target(self);
}

// RVA 0x64AE0; ?Release@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__06dcc45d26238226(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AE0U)));
    return target(self);
}

// RVA 0x64AF0; ?Release@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_271a58efbfb195f1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AF0U)));
    return target(self);
}

// RVA 0x64B00; ?Release@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_0cffc00bdfb57298(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B00U)));
    return target(self);
}

// RVA 0x64B10; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B10U)));
    return target(self, p0);
}

// RVA 0x64B40; ?RemoveAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_0e9bbe32f4512d02(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B40U)));
    return target(self, p0);
}

// RVA 0x64B50; ?RemoveAtEnd@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_d1ab3966b4a3cc2f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B50U)));
    return target(self);
}

// RVA 0x64B60; ?RemoveAtInternal@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_369971180de9e92f(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B60U)));
    return target(self, p0, p1);
}

// RVA 0x64CD0; ?ReplaceAll@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IVector_impl_struct_HSTRING_____1__ReplaceAll(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64CD0U)));
    return target(self, p0, p1);
}

// RVA 0x64CE0; ?ReplaceAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_296176af6aee4824(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64CE0U)));
    return target(self, p0, p1);
}

// RVA 0x64E34; ?ResizeStorage@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_e8f9f21fe6781790(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64E34U)));
    return target(self, p0);
}

// RVA 0x64EC0; ?Resolve@WeakReferenceImpl@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAUIInspectable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WeakReferenceImpl_Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64EC0U)));
    return target(self, p0, p1);
}

// RVA 0x64F20; ?RunningInAppContainer@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_RunningInAppContainer() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F20U)));
    return target();
}

// RVA 0x64F70; ?SetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_5459466874bfa2d4(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F70U)));
    return target(self, p0, p1);
}

// RVA 0x650C0; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65134; ?_EraseAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@AEAAXPEAPEAPEAUHSTRING__@@PEAI@Z; PDB internal.
inline void Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_10958395be5adff5(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65134U)));
    target(self, p0, p1);
}

// RVA 0x6516C; ?_Free@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@CAXPEAPEAUHSTRING__@@I@Z; PDB internal.
inline void Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_15093b65b108ad92(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6516CU)));
    target(p0, p1);
}

// RVA 0x651D0; ?get_Current@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__87e65b0b35d53515(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651D0U)));
    return target(self, p0);
}

// RVA 0x65220; ?get_HasCurrent@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorIterator_struct_HSTRING_____class_Windows__Foundation__Collections__c51100e3cafe43cd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65220U)));
    return target(self, p0);
}

// RVA 0x65290; ?get_Size@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Int_4bc3709ab3e8e38c(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65290U)));
    return target(self, p0);
}

// RVA 0x65330; ?get_Size@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__De_a2a937f7de4d492f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65330U)));
    return target(self, p0);
}

// RVA 0x654F8; ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAcProcessCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x654F8U)));
    target(p0);
}

// RVA 0x65594; ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogAppContainerCreationFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65594U)));
    target(p0);
}

// RVA 0x65630; ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogAttributeListGenerationError(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65630U)));
    target(p0, p1);
}

// RVA 0x656DC; ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z; PDB internal.
inline void TelemetryHelper_LogContainerNotFoundError(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x656DCU)));
    target(p0);
}

// RVA 0x65768; ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolatedProcessSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65768U)));
    target();
}

// RVA 0x657E8; ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogCreateIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657E8U)));
    target();
}

// RVA 0x65868; ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogCreateNormalProcessError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65868U)));
    target(p0);
}

// RVA 0x65904; ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogDeleteContainerError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65904U)));
    target(p0);
}

// RVA 0x659A0; ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ; PDB internal.
inline void TelemetryHelper_LogDeleteIsolationContainerSuccess() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659A0U)));
    target();
}

// RVA 0x65A20; ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogIsolatedProcessTokenCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A20U)));
    target(p0, p1);
}

// RVA 0x65ACC; ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65ACCU)));
    target(p0, p1);
}

// RVA 0x65B78; ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogRestrictedAppContainerCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B78U)));
    target(p0, p1);
}

// RVA 0x65C24; ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z; PDB internal.
inline void TelemetryHelper_LogUiRacProcessCreationFailure(std::int32_t p0, const void* p1) {
    using Fn = void (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C24U)));
    target(p0, p1);
}

// RVA 0x65CD0; ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z; PDB internal.
inline void TelemetryHelper_LogUnknownParsingError(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65CD0U)));
    target(p0);
}

// RVA 0x66620; ?IsTextChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTextChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66620U)));
    return target(p0);
}

// RVA 0x6665C; ?IsValidChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6665CU)));
    return target(p0);
}

// RVA 0x666A0; ?IsValidFirstIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidFirstIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x666A0U)));
    return target(p0);
}

// RVA 0x666D4; ?IsValidIdChar@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidIdChar(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x666D4U)));
    return target(p0);
}

// RVA 0x66710; ?IsWhitespace@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWhitespace(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66710U)));
    return target(p0);
}

// RVA 0x66738; ?abandonCur@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_abandonCur(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66738U)));
    target(self);
}

// RVA 0x6677C; ?construct@XmlInputBuffer@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6677CU)));
    return target();
}

// RVA 0x6680C; ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_construct(void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6680CU)));
    return target(p0, p1, p2);
}

// RVA 0x668F8; ?eat@XmlInputBuffer@@QEAAXK@Z; PDB internal.
inline void XmlInputBuffer_eat(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x668F8U)));
    target(self, p0);
}

// RVA 0x66938; ?eatString@XmlInputBuffer@@QEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* XmlInputBuffer_eatString(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66938U)));
    return target(self);
}

// RVA 0x669DC; ?eatWhitespace@XmlInputBuffer@@QEAAXXZ; PDB internal.
inline void XmlInputBuffer_eatWhitespace(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x669DCU)));
    target(self);
}

// RVA 0x66A50; ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A50U)));
    return target(p0, p1);
}

// RVA 0x66FF0; ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66FF0U)));
    return target(p0, p1);
}

// RVA 0x671EC; ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x671ECU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x673F0; ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x673F0U)));
    return target(p0, p1);
}

// RVA 0x6781C; ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_parsePassive(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6781CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x67F2C; ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_parsePassive(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F2CU)));
    return target(p0, p1);
}

// RVA 0x680D4; ?popMode@XmlParserState@@QEAAXXZ; PDB internal.
inline void XmlParserState_popMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680D4U)));
    target(self);
}

// RVA 0x68154; ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlInputBuffer_postBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68154U)));
    return target(self, p0, p1);
}

// RVA 0x6829C; ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlStreamProcessor_processBuffer(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6829CU)));
    return target(self, p0, p1);
}

// RVA 0x68450; ?reportError@XmlParserState@@QEAAXPEBG@Z; PDB internal.
inline void XmlParserState_reportError(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68450U)));
    target(self, p0);
}

// RVA 0x6846C; ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ; PDB internal.
[[nodiscard]] inline void* XmlStreamProcessor_retrieveDocument(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6846CU)));
    return target(self);
}

// RVA 0x68508; ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z; PDB internal.
inline void XmlParserState_setCur(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68508U)));
    target(self, p0);
}

// RVA 0x68970; ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68970U)));
    return target(self, p0);
}

// RVA 0x68980; ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68980U)));
    return target(self, p0);
}

// RVA 0x68990; ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68990U)));
    return target(self, p0);
}

// RVA 0x68AA0; ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_addContents_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68AA0U)));
    return target(self, p0);
}

// RVA 0x68AFC; ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68AFCU)));
    return target(self, p0);
}

// RVA 0x68B70; ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlNodeSet_addNodeSet(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B70U)));
    return target(self, p0);
}

// RVA 0x68C0C; ?append@XmlListNode@@QEAAHPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlListNode_append(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C0CU)));
    return target(self, p0);
}

// RVA 0x68C28; ?construct@XmlDocument@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_construct() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C28U)));
    return target();
}

// RVA 0x68CBC; ?construct@XmlTagPair@@SAPEAV1@PEAG@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_construct(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68CBCU)));
    return target(p0);
}

// RVA 0x68D60; ?deleteList@XmlListNode@@QEAAXXZ; PDB internal.
inline void XmlListNode_deleteList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68D60U)));
    target(self);
}

// RVA 0x68DA4; ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_iteratorNext(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68DA4U)));
    return target(self, p0);
}

// RVA 0x68DD0; ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlAttr_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68DD0U)));
    return target(self, p0);
}

// RVA 0x68E60; ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlComment_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E60U)));
    return target(self, p0);
}

// RVA 0x68ED0; ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlDocument_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68ED0U)));
    return target(self, p0);
}

// RVA 0x68F30; ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlProcInst_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F30U)));
    return target(self, p0);
}

// RVA 0x68FC0; ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlTagPair_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68FC0U)));
    return target(self, p0);
}

// RVA 0x69160; ?output@XmlText@@UEAAHP6AHPEBG@Z@Z; PDB internal.
[[nodiscard]] inline std::int32_t XmlText_output(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69160U)));
    return target(self, p0);
}

// RVA 0x69180; ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlAttr_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69180U)));
    return target(self);
}

// RVA 0x69230; ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlComment_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69230U)));
    return target(self);
}

// RVA 0x692A0; ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlDocument_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x692A0U)));
    return target(self);
}

// RVA 0x692B0; ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlProcInst_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x692B0U)));
    return target(self);
}

// RVA 0x69360; ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlTagPair_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69360U)));
    return target(self);
}

// RVA 0x693B0; ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ; PDB internal.
[[nodiscard]] inline void* XmlText_shallowCopy(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x693B0U)));
    return target(self);
}

// RVA 0x69420; ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlAttr_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69420U)));
    return target(self, p0);
}

// RVA 0x69510; ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlComment_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69510U)));
    return target(self, p0);
}

// RVA 0x695A0; ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlDocument_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x695A0U)));
    return target(self, p0);
}

// RVA 0x69630; ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z; PDB internal.
[[nodiscard]] inline void* XmlNodeSet_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69630U)));
    return target(self, p0);
}

// RVA 0x69730; ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlProcInst_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69730U)));
    return target(self, p0);
}

// RVA 0x69820; ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlTagPair_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69820U)));
    return target(self, p0);
}

// RVA 0x69930; ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z; PDB internal.
[[nodiscard]] inline void* XmlText_syncParent(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69930U)));
    return target(self, p0);
}

// RVA 0x699C0; ?release@ObjBase@@UEAAXXZ; PDB internal.
inline void ObjBase_release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x699C0U)));
    target(self);
}

} // namespace windissect_calls

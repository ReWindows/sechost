#pragma once

#include <cstddef>
#include <cstdint>
#include <exception>
#include <new>
#include <typeinfo>

// Forward declarations (automatically generated)
class WindissectOpaque;
class CTypeWrapper; class Capability; class Destroy; class ETWP_BUFFER_QUEUE; class ETW_BUFFER_HEADER; class ETW_OPEN_TRACE_OPTIONS; class EtwpGuidHash; class FEATURE_LOGGED_TRAITS; class FEATURE_STATE_CHANGE_SUBSCRIPTION__; class HBITMAP__; class HBRUSH__; class HDC__; class HDESK__; class HFONT__; class HINSTANCE__; class HKEY__; class HMONITOR__; class HRGN__; class HSTRING__; class HWINSTA__; class HWND__; class IStream; class IsolationConfig; class IsolationContainer; class MitigationOptions; class ObjBase; class PROCESS_TRACE_BUFFER_REF_ENTRY; class PredefinedIsolationManifests; class ReleaseSRWLockExclusive; class SC_HANDLE__; class SERVICE_STATUS_HANDLE__; class SP; class SP_HLOCAL; class SP_MEM; class UNWIND_INFO_V3const; class XmlAttr; class XmlComment; class XmlDocument; class XmlInputBuffer; class XmlListNode; class XmlNode; class XmlNodeSet; class XmlParserState; class XmlProcInst; class XmlStreamProcessor; class XmlTagPair; class XmlText; class _ACL; class _BLENDFUNCTION; class _CONTEXT; class _ETW_EVENT_INFO; class _EVENT_FILTER_DESCRIPTOR; class _EVENT_RECORD; class _EVENT_TRACE; class _EVENT_TRACE_CALLBACK; class _EVENT_TRACE_LOGFILEW; class _EVENT_TRACE_PROPERTIES; class _EXCEPTION_RECORD; class _FindFirstFind; class _GUID; class _HANDLER_FUNCTION_TYPE; class _INTERNAL_DISPATCH_ENTRY; class _INTERNAL_DISPATCH_TABLE; class _ISOLATION_CONTAINER; class _ISOLATION_MANIFSET_PROPERTIES; class _ISO_ISOLATION_OPTIONS; class _ISO_PROCESS_CREATION_OPTIONS; class _InsertPosResult; class _LARGE_INTEGER; class _LIST_ENTRY; class _OVERLAPPED; class _PERFINFO_GROUPMASK; class _PROCESS_INFORMATION; class _PS_MITIGATION_OPTIONS_MAP; class _REALTIME_TRACE_PROPERTIES; class _RTL_RUN_ONCE; class _RTL_SRWLOCK; class _SCC_NOTIFY_BLOCK; class _SCC_PENDING_CALLBACK_BLOCK; class _SCC_SERVER_NOTIFY_LIST; class _SC_CONTROL_MESSAGE_OUT_PARAMS; class _SC_RPC_NOTIFY_PARAMS_LIST; class _SERVICE_NOTIFY_2W; class _SERVICE_TABLE_ENTRYA; class _SERVICE_TABLE_ENTRYW; class _SERVICE_TRIGGER_INFO; class _SID_AND_ATTRIBUTES; class _STARTUPINFOEXW; class _SYSTEM_TRACE_HEADER; class _THREAD_STARTUP_PARMSA; class _THREAD_STARTUP_PARMSW; class _TIME_ZONE_INFORMATION; class _TP_CALLBACK_INSTANCE; class _TP_TIMER; class _TRACELOG_CONTEXT; class _TRACE_BUFFER_LIST_ENTRY; class _TRACE_LOGFILE_HEADER; class _TRACE_STREAM_CONTEXT; class _TRACE_STREAM_HEAP; class _TRIVERTEX; class _UNICODE_STRING; class _USERVICE_NOTIFY_CLIENT_IDENTIFIERS; class _WIN32K_SYSCALL_FILTER; class _WMI_BUFFER_HEADER; class _WMI_LOGGER_INFORMATION; class _WNF_STATE_NAME; class _WNF_TYPE_ID; class __WIL_RTL_FEATURE_USAGE_DATA; class __WIL__WNF_STATE_NAME; class _devicemodeW; class _tlgProvider_t; class _tlgWrapSz; class _tlgWrapperArray; class _tlgWrapperByRef; class _tlgWrapperByVal; class tagBITMAPINFO; class tagDRAWTEXTPARAMS; class tagLOGFONTW; class tagMONITORINFO; class tagPOINT; class tagRECT; class thunk; class wil_FeatureState; class wil_details_FeatureReportingCache; class wil_details_FeatureStateCache; class wil_details_FeatureUsageSRUM; class zerofill_t; 
namespace IsolationApi { class TelemetryHelper; } 
namespace IsolationPolicy { class TelemetryHelper; } 
namespace Microsoft { namespace WRL { class ComPtr; class FtmBase; } } 
namespace Microsoft { namespace WRL { namespace Details { class ComPtrRef; class Dummy; } } } 
namespace Microsoft { namespace WRL { namespace Wrappers { class HStringReference; } } } 
namespace Windows { namespace ApplicationModel { namespace Core { class IRestrictedAppContainer; class IRestrictedAppContainerStatics; class RestrictedAppContainer; } } } 
namespace Windows { namespace ApplicationModel { namespace ExtendedExecution { namespace Foreground { class IExtendedExecutionForegroundSession; } } } } 
namespace Windows { namespace Foundation { class IAsyncAction; class IAsyncOperation; } } 
namespace Windows { namespace Foundation { namespace Collections { class IVector; } } } 
namespace Windows { namespace Foundation { namespace Collections { namespace Detail { class IVectorStatics; } } } } 
namespace Windows { namespace Foundation { namespace Collections { namespace Internal { class DefaultEqualityPredicate; class DefaultLifetimeTraits; class DefaultVectorOptions; class Vector; } } } } 
namespace __gshandler_internal { class _GsFailureOnError; } 
namespace utl { class _DlistConstIt; class _DlistIt; class _HashBucket; class _HashNode; class _HashTable; class allocator; class equal_to; class hash; class pair; } 
namespace wil { class FailureInfo; class process_heap_deleter; class srwlock; class unique_any_t; } 
namespace wil { namespace details { class DestroyThreadPoolTimer; class ResultStatus; class SystemThreadPoolMethods; class ThreadFailureCallbackHolder; class resource_policy; class unique_storage; } } 
namespace wil { namespace details_abi { class FeatureStateData; class ProcessLocalData; class ProcessLocalStorageData; class RawUsageIndex; class ThreadLocalData; class UsageIndexProperty; class UsageIndexes; class heap_buffer; class heap_vector; } } 
namespace wistd { class function; class integral_constant; class unique_ptr; } 
namespace wistd { namespace __function { class __base; } } 


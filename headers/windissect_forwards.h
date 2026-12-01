#pragma once

#include <cstddef>
#include <cstdint>
#include <exception>
#include <new>
#include <typeinfo>

// Forward declarations (automatically generated)
class WindissectOpaque;
class Capability; class Destroy; class DeviceCapabilitySids; class FEATURE_STATE_CHANGE_SUBSCRIPTION__; class HINSTANCE__; class HKEY__; class HSTRING__; class IInspectable; class IStream; class IUnknown; class IWeakReference; class IsolationConfig; class IsolationContainer; class MitigationOptionNames; class MitigationOptions; class ObjBase; class PredefinedIsolationManifests; class SC_HANDLE__; class SERVICE_STATUS_HANDLE__; class XmlAttr; class XmlComment; class XmlDocument; class XmlInputBuffer; class XmlListNode; class XmlNode; class XmlNodeSet; class XmlParserState; class XmlProcInst; class XmlStreamProcessor; class XmlTagPair; class XmlText; class _ACL; class _CONTEXT; class _ETW_EVENT_INFO; class _EVENT_FILTER_DESCRIPTOR; class _EVENT_RECORD; class _EVENT_TRACE; class _EVENT_TRACE_CALLBACK; class _EVENT_TRACE_LOGFILEW; class _EVENT_TRACE_PROPERTIES; class _EXCEPTION_RECORD; class _GUID; class _HANDLER_FUNCTION_TYPE; class _INTERNAL_DISPATCH_ENTRY; class _INTERNAL_DISPATCH_TABLE; class _ISOLATION_CONTAINER; class _ISOLATION_MANIFSET_PROPERTIES; class _ISO_ISOLATION_OPTIONS; class _ISO_PROCESS_CREATION_OPTIONS; class _LARGE_INTEGER; class _LIST_ENTRY; class _OVERLAPPED; class _PERFINFO_GROUPMASK; class _PROCESS_INFORMATION; class _PS_MITIGATION_OPTIONS_MAP; class _RTL_RUN_ONCE; class _SCC_NOTIFY_BLOCK; class _SCC_PENDING_CALLBACK_BLOCK; class _SCC_SERVER_NOTIFY_LIST; class _SC_CONTROL_MESSAGE_OUT_PARAMS; class _SC_RPC_NOTIFY_PARAMS_LIST; class _SERVICE_NOTIFY_2W; class _SERVICE_TABLE_ENTRYA; class _SERVICE_TABLE_ENTRYW; class _SERVICE_TRIGGER_INFO; class _SID_AND_ATTRIBUTES; class _STARTUPINFOEXW; class _SYSTEM_TRACE_HEADER; class _THREAD_STARTUP_PARMSA; class _THREAD_STARTUP_PARMSW; class _TIME_ZONE_INFORMATION; class _TP_TIMER; class _TRACELOG_CONTEXT; class _TRACE_BUFFER_LIST_ENTRY; class _TRACE_LOGFILE_HEADER; class _TRACE_STREAM_CONTEXT; class _TRACE_STREAM_HEAP; class _UNICODE_STRING; class _USERVICE_NOTIFY_CLIENT_IDENTIFIERS; class _WIN32K_SYSCALL_FILTER; class _WMI_BUFFER_HEADER; class _WMI_LOGGER_INFORMATION; class _WMI_TRACE_PACKET; class __WIL__WNF_STATE_NAME; class __WIL__WNF_TYPE_ID; class __WIL__WNF_USER_SUBSCRIPTION; class _tlgProvider_t; class _tlgWrapSz; class _tlgWrapperByVal; class permission; class thunk; class wil_FeatureState; class wil_details_FeatureReportingCache; class wil_details_FeatureStateCache; class wil_details_FeatureUsageSRUM; class zerofill_t; 
namespace IsolationApi { class TelemetryHelper; } 
namespace IsolationPolicy { class TelemetryHelper; } 
namespace Microsoft { namespace WRL { class ComPtr; class FtmBase; class RuntimeClassFlags; } } 
namespace Microsoft { namespace WRL { namespace Details { class ComPtrRef; class Dummy; class RuntimeClassImpl; class StrongReference; class WeakReferenceImpl; } } } 
namespace Microsoft { namespace WRL { namespace Wrappers { class HStringReference; } } } 
namespace Windows { namespace ApplicationModel { namespace Core { class IRestrictedAppContainer; class IRestrictedAppContainerStatics; class RestrictedAppContainer; } } } 
namespace Windows { namespace ApplicationModel { namespace ExtendedExecution { namespace Foreground { class IExtendedExecutionForegroundSession; } } } } 
namespace Windows { namespace Foundation { class IAsyncAction; class IAsyncActionCompletedHandler; class IAsyncOperation; class IAsyncOperationCompletedHandler; } } 
namespace Windows { namespace Foundation { namespace Collections { class IIterable; class IIterator; class IIterator_impl; class IVectorView; class IVectorView_impl; class IVector_impl; } } } 
namespace Windows { namespace Foundation { namespace Collections { namespace Internal { class DefaultEqualityPredicate; class DefaultLifetimeTraits; class DefaultVectorOptions; class SimpleVectorIterator; class SimpleVectorView; class Vector; } } } } 
namespace XWinRT { class ComLock; class IntVersionTag; class SerializingLockPolicy; } 
namespace XWinRT { namespace detail { class AcquireRead; class AcquireWrite; class LockHolder; } } 
namespace utl { class _DlistConstIt; class _DlistIt; class _HashNode; class integral_constant; class pair; } 
namespace wil { class FailureInfo; class err_returncode_policy; class mutex_t; class process_heap_deleter; class srwlock; class unique_any_t; } 
namespace wil { namespace details { class CloseHandle; class DestroyThreadPoolTimer; class EnabledStateManager; class FeatureStateManager; class ReleaseMutex; class SystemThreadPoolMethods; class ThreadFailureCallbackHolder; class UnsubscribeWilWnf; class resource_policy; class unique_storage; } } 
namespace wil { namespace details_abi { class FeatureStateData; class ProcessLocalData; class ProcessLocalStorageData; class RawUsageIndex; class SemaphoreValue; class ThreadLocalData; class UsageIndexProperty; class UsageIndexes; class heap_vector; } } 
namespace wistd { class function; class integral_constant; class unique_ptr; } 
namespace wistd { namespace __function { class __base; } } 


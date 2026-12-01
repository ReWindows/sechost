//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)>::`vftable'", rva: 0x71268, first_slot: 0, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::`vftable'", rva: 0x71290, first_slot: 5, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::Details::WeakReferenceImpl::`vftable'", rva: 0x712B8, first_slot: 10, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ObjBase::`vftable'", rva: 0x712E0, first_slot: 15, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlTagPair::`vftable'", rva: 0x712F0, first_slot: 17, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlAttr::`vftable'", rva: 0x71350, first_slot: 29, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlComment::`vftable'", rva: 0x713B0, first_slot: 41, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlDocument::`vftable'", rva: 0x71410, first_slot: 53, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlProcInst::`vftable'", rva: 0x71470, first_slot: 65, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlText::`vftable'", rva: 0x714D0, first_slot: 77, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x7D010, first_slot: 89, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'", rva: 0x7D058, first_slot: 98, slot_count: 19, confidence: "likely" },
    VTableInfo { name: "const `long __cdecl WaitForCompletion<struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, struct Windows::Foundation::IAsyncOperation<class Windows::ApplicationModel::Core::RestrictedAppContainer *> >(struct Windows::Foundation::IAsyncOperation<class Windows::ApplicationModel::Core::RestrictedAppContainer *> *, enum tagCOWAIT_FLAGS, void *)'::`2'::FTMEventDelegate::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>'}", rva: 0x7D0F0, first_slot: 117, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x7D118, first_slot: 122, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>'}", rva: 0x7D150, first_slot: 129, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>::`vftable'", rva: 0x7D178, first_slot: 134, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'", rva: 0x7D198, first_slot: 138, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x7D1F0, first_slot: 149, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const `long __cdecl WaitForCompletion<struct Windows::Foundation::IAsyncActionCompletedHandler, struct Windows::Foundation::IAsyncAction>(struct Windows::Foundation::IAsyncAction *, enum tagCOWAIT_FLAGS, void *)'::`2'::FTMEventDelegate::`vftable'{for `Windows::Foundation::IAsyncActionCompletedHandler'}", rva: 0x7D228, first_slot: 156, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x7D250, first_slot: 161, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x7D270, first_slot: 165, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x7D2A8, first_slot: 172, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x7D2F0, first_slot: 181, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x7D310, first_slot: 185, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncActionCompletedHandler'}", rva: 0x7D348, first_slot: 192, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::FtmBase::`vftable'", rva: 0x7D370, first_slot: 197, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::`vftable'{for `Windows::Foundation::Collections::IIterator<struct HSTRING__*>'}", rva: 0x7D3B8, first_slot: 206, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Windows::Foundation::Collections::IIterator<struct HSTRING__*>'}", rva: 0x7D410, first_slot: 217, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `IWeakReferenceSource'}", rva: 0x7D468, first_slot: 228, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'", rva: 0x7D488, first_slot: 232, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct IWeakReferenceSource>'}", rva: 0x7D4E0, first_slot: 243, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct IWeakReference>::`vftable'", rva: 0x7D500, first_slot: 247, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const `long __cdecl WaitForCompletion<struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, struct Windows::Foundation::IAsyncOperation<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult> >(struct Windows::Foundation::IAsyncOperation<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult> *, enum tagCOWAIT_FLAGS, void *)'::`2'::FTMEventDelegate::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>'}", rva: 0x7D528, first_slot: 252, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x7D550, first_slot: 257, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct IWeakReferenceSource>'}", rva: 0x7D570, first_slot: 261, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x7D590, first_slot: 265, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'", rva: 0x7D5D8, first_slot: 274, slot_count: 19, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>'}", rva: 0x7D670, first_slot: 293, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const XmlParserState::`vftable'", rva: 0x7D698, first_slot: 298, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlInputBuffer::`vftable'", rva: 0x7D6A8, first_slot: 300, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlStreamProcessor::`vftable'", rva: 0x7D6B8, first_slot: 302, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlNodeSet::`vftable'", rva: 0x7D6C8, first_slot: 304, slot_count: 2, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x71268, slot: 0, byte_offset: 0, target_rva: 0x4F980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71268, slot: 1, byte_offset: 8, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71268, slot: 2, byte_offset: 16, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71268, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71268, slot: 4, byte_offset: 32, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71290, slot: 0, byte_offset: 0, target_rva: 0x4F980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71290, slot: 1, byte_offset: 8, target_rva: 0x529D0, target_id: Some("?__clone@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEBAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71290, slot: 2, byte_offset: 16, target_rva: 0x52A00, target_id: Some("?__move@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71290, slot: 3, byte_offset: 24, target_rva: 0x176D0, target_id: Some("?destroy@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71290, slot: 4, byte_offset: 32, target_rva: 0x4F910, target_id: Some("??R?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAA_N$$QEAPEAX$$QEA_K01$$QEAI@Z"), target_name: Some("public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712B8, slot: 0, byte_offset: 0, target_rva: 0x6A1E0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712B8, slot: 1, byte_offset: 8, target_rva: 0x67610, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712B8, slot: 2, byte_offset: 16, target_rva: 0x6A550, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712B8, slot: 3, byte_offset: 24, target_rva: 0x6AA00, target_id: Some("?Resolve@WeakReferenceImpl@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAUIInspectable@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::WeakReferenceImpl::Resolve(struct _GUID const &, struct IInspectable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712B8, slot: 4, byte_offset: 32, target_rva: 0x674D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x712E0, slot: 0, byte_offset: 0, target_rva: 0x6CEF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x712E0, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 0, byte_offset: 0, target_rva: 0x6F5E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 3, byte_offset: 24, target_rva: 0x17850, target_id: Some("?getType@XmlTagPair@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlTagPair::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 4, byte_offset: 32, target_rva: 0x177D0, target_id: Some("?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlTagPair::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 5, byte_offset: 40, target_rva: 0x177E0, target_id: Some("?getName@XmlTagPair@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlTagPair::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 6, byte_offset: 48, target_rva: 0x17880, target_id: Some("?getValue@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 7, byte_offset: 56, target_rva: 0x6F7F0, target_id: Some("?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 8, byte_offset: 64, target_rva: 0x6F6A0, target_id: Some("?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 9, byte_offset: 72, target_rva: 0x706A0, target_id: Some("?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlTagPair::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 10, byte_offset: 80, target_rva: 0x701D0, target_id: Some("?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlTagPair::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x712F0, slot: 11, byte_offset: 88, target_rva: 0x6FDD0, target_id: Some("?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 0, byte_offset: 0, target_rva: 0x6F4A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 3, byte_offset: 24, target_rva: 0x17810, target_id: Some("?getType@XmlAttr@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlAttr::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 4, byte_offset: 32, target_rva: 0x177C0, target_id: Some("?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 5, byte_offset: 40, target_rva: 0x177E0, target_id: Some("?getName@XmlAttr@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlAttr::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 6, byte_offset: 48, target_rva: 0x17870, target_id: Some("?getValue@XmlAttr@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlAttr::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 7, byte_offset: 56, target_rva: 0x177A0, target_id: Some("?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 8, byte_offset: 64, target_rva: 0x17790, target_id: Some("?addContents@XmlNode@@UEAAHPEAV1@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 9, byte_offset: 72, target_rva: 0x70290, target_id: Some("?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlAttr::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 10, byte_offset: 80, target_rva: 0x6FFF0, target_id: Some("?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlAttr::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71350, slot: 11, byte_offset: 88, target_rva: 0x6FB30, target_id: Some("?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlAttr::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 0, byte_offset: 0, target_rva: 0x6F4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 3, byte_offset: 24, target_rva: 0x17820, target_id: Some("?getType@XmlComment@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlComment::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 4, byte_offset: 32, target_rva: 0x177C0, target_id: Some("?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 5, byte_offset: 40, target_rva: 0x177F0, target_id: Some("?getName@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 6, byte_offset: 48, target_rva: 0x17880, target_id: Some("?getValue@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 7, byte_offset: 56, target_rva: 0x177A0, target_id: Some("?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 8, byte_offset: 64, target_rva: 0x17790, target_id: Some("?addContents@XmlNode@@UEAAHPEAV1@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 9, byte_offset: 72, target_rva: 0x70370, target_id: Some("?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlComment::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 10, byte_offset: 80, target_rva: 0x700A0, target_id: Some("?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlComment::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x713B0, slot: 11, byte_offset: 88, target_rva: 0x6FC00, target_id: Some("?output@XmlComment@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlComment::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 0, byte_offset: 0, target_rva: 0x6F520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 3, byte_offset: 24, target_rva: 0x17830, target_id: Some("?getType@XmlDocument@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlDocument::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 4, byte_offset: 32, target_rva: 0x177B0, target_id: Some("?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlDocument::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 5, byte_offset: 40, target_rva: 0x177F0, target_id: Some("?getName@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 6, byte_offset: 48, target_rva: 0x17880, target_id: Some("?getValue@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 7, byte_offset: 56, target_rva: 0x6F680, target_id: Some("?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 8, byte_offset: 64, target_rva: 0x6F660, target_id: Some("?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 9, byte_offset: 72, target_rva: 0x70400, target_id: Some("?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlDocument::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 10, byte_offset: 80, target_rva: 0x70110, target_id: Some("?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlDocument::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71410, slot: 11, byte_offset: 88, target_rva: 0x6FC90, target_id: Some("?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 0, byte_offset: 0, target_rva: 0x6F5A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 3, byte_offset: 24, target_rva: 0x17840, target_id: Some("?getType@XmlProcInst@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlProcInst::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 4, byte_offset: 32, target_rva: 0x177C0, target_id: Some("?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 5, byte_offset: 40, target_rva: 0x177E0, target_id: Some("?getName@XmlProcInst@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlProcInst::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 6, byte_offset: 48, target_rva: 0x17880, target_id: Some("?getValue@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 7, byte_offset: 56, target_rva: 0x177A0, target_id: Some("?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 8, byte_offset: 64, target_rva: 0x17790, target_id: Some("?addContents@XmlNode@@UEAAHPEAV1@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 9, byte_offset: 72, target_rva: 0x705C0, target_id: Some("?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlProcInst::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 10, byte_offset: 80, target_rva: 0x70120, target_id: Some("?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlProcInst::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x71470, slot: 11, byte_offset: 88, target_rva: 0x6FD00, target_id: Some("?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlProcInst::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 0, byte_offset: 0, target_rva: 0x6F620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 2, byte_offset: 16, target_rva: 0x17800, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 3, byte_offset: 24, target_rva: 0x17860, target_id: Some("?getType@XmlText@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlText::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 4, byte_offset: 32, target_rva: 0x177C0, target_id: Some("?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 5, byte_offset: 40, target_rva: 0x177F0, target_id: Some("?getName@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 6, byte_offset: 48, target_rva: 0x17880, target_id: Some("?getValue@XmlNode@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlNode::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 7, byte_offset: 56, target_rva: 0x177A0, target_id: Some("?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 8, byte_offset: 64, target_rva: 0x17790, target_id: Some("?addContents@XmlNode@@UEAAHPEAV1@@Z"), target_name: Some("public: virtual int __cdecl XmlNode::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 9, byte_offset: 72, target_rva: 0x707D0, target_id: Some("?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlText::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 10, byte_offset: 80, target_rva: 0x70220, target_id: Some("?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlText::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x714D0, slot: 11, byte_offset: 88, target_rva: 0x6FFD0, target_id: Some("?output@XmlText@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlText::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 0, byte_offset: 0, target_rva: 0x1B890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 1, byte_offset: 8, target_rva: 0x1B6D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 2, byte_offset: 16, target_rva: 0x1B970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 3, byte_offset: 24, target_rva: 0x69770, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 4, byte_offset: 32, target_rva: 0x69600, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 5, byte_offset: 40, target_rva: 0x6A050, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 6, byte_offset: 48, target_rva: 0x6AE90, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 7, byte_offset: 56, target_rva: 0x6A5F0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D010, slot: 8, byte_offset: 64, target_rva: 0x68980, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 0, byte_offset: 0, target_rva: 0x6A190, target_id: Some("?QueryInterface@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 1, byte_offset: 8, target_rva: 0x67590, target_id: Some("?AddRef@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 2, byte_offset: 16, target_rva: 0x6A5E0, target_id: Some("?Release@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 3, byte_offset: 24, target_rva: 0x68FD0, target_id: Some("?GetIids@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 4, byte_offset: 32, target_rva: 0x69710, target_id: Some("?GetRuntimeClassName@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 5, byte_offset: 40, target_rva: 0x17780, target_id: Some("?GetTrustLevel@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 6, byte_offset: 48, target_rva: 0x68E80, target_id: Some("?GetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetAt(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 7, byte_offset: 56, target_rva: 0x6B0D0, target_id: Some("?get_Size@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::get_Size(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 8, byte_offset: 64, target_rva: 0x697F0, target_id: Some("?GetView@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IVectorView@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetView(struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 9, byte_offset: 72, target_rva: 0x69AE0, target_id: Some("?IndexOf@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 10, byte_offset: 80, target_rva: 0x6AD10, target_id: Some("?SetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::SetAt(unsigned int, struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 11, byte_offset: 88, target_rva: 0x69D20, target_id: Some("?InsertAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::InsertAt(unsigned int, struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 12, byte_offset: 96, target_rva: 0x6A620, target_id: Some("?RemoveAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAt(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 13, byte_offset: 104, target_rva: 0x67630, target_id: Some("?Append@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Append(struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 14, byte_offset: 112, target_rva: 0x6A630, target_id: Some("?RemoveAtEnd@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAtEnd(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 15, byte_offset: 120, target_rva: 0x676A0, target_id: Some("?Clear@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Clear(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 16, byte_offset: 128, target_rva: 0x69400, target_id: Some("?GetMany@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 17, byte_offset: 136, target_rva: 0x6A7F0, target_id: Some("?ReplaceAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::ReplaceAll(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D058, slot: 18, byte_offset: 144, target_rva: 0x673D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D0F0, slot: 0, byte_offset: 0, target_rva: 0x6A1B0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D0F0, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D0F0, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D0F0, slot: 3, byte_offset: 24, target_rva: 0x69F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D0F0, slot: 4, byte_offset: 32, target_rva: 0x67410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 0, byte_offset: 0, target_rva: 0x1B850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 1, byte_offset: 8, target_rva: 0x1B6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 2, byte_offset: 16, target_rva: 0x1B950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 3, byte_offset: 24, target_rva: 0x1B710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 4, byte_offset: 32, target_rva: 0x1B730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 5, byte_offset: 40, target_rva: 0x1B790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D118, slot: 6, byte_offset: 48, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D150, slot: 0, byte_offset: 0, target_rva: 0x6A1C0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D150, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D150, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D150, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D150, slot: 4, byte_offset: 32, target_rva: 0x672B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D178, slot: 0, byte_offset: 0, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D178, slot: 1, byte_offset: 8, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D178, slot: 2, byte_offset: 16, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D178, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 0, byte_offset: 0, target_rva: 0x6A1A0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 1, byte_offset: 8, target_rva: 0x67590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 2, byte_offset: 16, target_rva: 0x6A440, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 3, byte_offset: 24, target_rva: 0x69050, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 4, byte_offset: 32, target_rva: 0x69680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 5, byte_offset: 40, target_rva: 0x69740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 6, byte_offset: 48, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 7, byte_offset: 56, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 8, byte_offset: 64, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 9, byte_offset: 72, target_rva: 0x691A0, target_id: Some("?GetMany@?$IVectorView_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IVectorView_impl<struct HSTRING__*, 1>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D198, slot: 10, byte_offset: 80, target_rva: 0x67270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 0, byte_offset: 0, target_rva: 0x1B810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 1, byte_offset: 8, target_rva: 0x1B6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 2, byte_offset: 16, target_rva: 0x1BA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 3, byte_offset: 24, target_rva: 0x1B6F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 4, byte_offset: 32, target_rva: 0x1B770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 5, byte_offset: 40, target_rva: 0x1B7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D1F0, slot: 6, byte_offset: 48, target_rva: 0x68A00, target_id: Some("?First@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D228, slot: 0, byte_offset: 0, target_rva: 0x6A1D0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D228, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D228, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D228, slot: 3, byte_offset: 24, target_rva: 0x69F80, target_id: Some("?Invoke@FTMEventDelegate@?1???$WaitForCompletion@UIAsyncActionCompletedHandler@Foundation@Windows@@UIAsyncAction@23@@@YAJPEAUIAsyncAction@Foundation@Windows@@W4tagCOWAIT_FLAGS@@PEAX@Z@UEAAJ0W4AsyncStatus@34ABI@@@Z"), target_name: Some("public: virtual long __cdecl `long __cdecl WaitForCompletion<struct Windows::Foundation::IAsyncActionCompletedHandler, struct Windows::Foundation::IAsyncAction>(struct Windows::Foundation::IAsyncAction *, enum tagCOWAIT_FLAGS, void *)'::`2'::FTMEventDelegate::Invoke(struct Windows::Foundation::IAsyncAction *, enum ABI::Windows::Foundation::AsyncStatus)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D228, slot: 4, byte_offset: 32, target_rva: 0x67490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D250, slot: 0, byte_offset: 0, target_rva: 0x1B7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D250, slot: 1, byte_offset: 8, target_rva: 0x1B690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D250, slot: 2, byte_offset: 16, target_rva: 0x1B8F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D250, slot: 3, byte_offset: 24, target_rva: 0x69990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 0, byte_offset: 0, target_rva: 0x1B810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 1, byte_offset: 8, target_rva: 0x1B6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 2, byte_offset: 16, target_rva: 0x1B910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 3, byte_offset: 24, target_rva: 0x1B6F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 4, byte_offset: 32, target_rva: 0x1B730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 5, byte_offset: 40, target_rva: 0x1B790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D270, slot: 6, byte_offset: 48, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 0, byte_offset: 0, target_rva: 0x1B870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 1, byte_offset: 8, target_rva: 0x1B6D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 2, byte_offset: 16, target_rva: 0x1B970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 3, byte_offset: 24, target_rva: 0x69770, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 4, byte_offset: 32, target_rva: 0x69600, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 5, byte_offset: 40, target_rva: 0x6A050, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 6, byte_offset: 48, target_rva: 0x6AE90, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 7, byte_offset: 56, target_rva: 0x6A5F0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2A8, slot: 8, byte_offset: 64, target_rva: 0x68980, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2F0, slot: 0, byte_offset: 0, target_rva: 0x1B830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2F0, slot: 1, byte_offset: 8, target_rva: 0x1B690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2F0, slot: 2, byte_offset: 16, target_rva: 0x1B930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D2F0, slot: 3, byte_offset: 24, target_rva: 0x69990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 0, byte_offset: 0, target_rva: 0x1B850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 1, byte_offset: 8, target_rva: 0x1B6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 2, byte_offset: 16, target_rva: 0x1B9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 3, byte_offset: 24, target_rva: 0x1B710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 4, byte_offset: 32, target_rva: 0x1B750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 5, byte_offset: 40, target_rva: 0x1B7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D310, slot: 6, byte_offset: 48, target_rva: 0x689B0, target_id: Some("?First@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D348, slot: 0, byte_offset: 0, target_rva: 0x6A1D0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D348, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D348, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D348, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D348, slot: 4, byte_offset: 32, target_rva: 0x672B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 0, byte_offset: 0, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 1, byte_offset: 8, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 2, byte_offset: 16, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 3, byte_offset: 24, target_rva: 0x69770, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 4, byte_offset: 32, target_rva: 0x69600, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 5, byte_offset: 40, target_rva: 0x6A050, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 6, byte_offset: 48, target_rva: 0x6AE90, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 7, byte_offset: 56, target_rva: 0x6A5F0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D370, slot: 8, byte_offset: 64, target_rva: 0x68980, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 0, byte_offset: 0, target_rva: 0x6A180, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 1, byte_offset: 8, target_rva: 0x67530, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 2, byte_offset: 16, target_rva: 0x6A300, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 3, byte_offset: 24, target_rva: 0x68F50, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 4, byte_offset: 32, target_rva: 0x69680, target_id: Some("?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 5, byte_offset: 40, target_rva: 0x69740, target_id: Some("?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 6, byte_offset: 48, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 7, byte_offset: 56, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 8, byte_offset: 64, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 9, byte_offset: 72, target_rva: 0x69190, target_id: Some("?GetMany@?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IIterator_impl<struct HSTRING__*, 1>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D3B8, slot: 10, byte_offset: 80, target_rva: 0x67230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 0, byte_offset: 0, target_rva: 0x6A180, target_id: Some("?QueryInterface@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 1, byte_offset: 8, target_rva: 0x67530, target_id: Some("?AddRef@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 2, byte_offset: 16, target_rva: 0x6A5C0, target_id: Some("?Release@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 3, byte_offset: 24, target_rva: 0x68F50, target_id: Some("?GetIids@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 4, byte_offset: 32, target_rva: 0x696B0, target_id: Some("?GetRuntimeClassName@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 5, byte_offset: 40, target_rva: 0x17780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 6, byte_offset: 48, target_rva: 0x6AFB0, target_id: Some("?get_Current@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Current(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 7, byte_offset: 56, target_rva: 0x6B000, target_id: Some("?get_HasCurrent@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_HasCurrent(unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 8, byte_offset: 64, target_rva: 0x6A0C0, target_id: Some("?MoveNext@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::MoveNext(unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 9, byte_offset: 72, target_rva: 0x691C0, target_id: Some("?GetMany@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D410, slot: 10, byte_offset: 80, target_rva: 0x67330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D468, slot: 0, byte_offset: 0, target_rva: 0x1B830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D468, slot: 1, byte_offset: 8, target_rva: 0x1B690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D468, slot: 2, byte_offset: 16, target_rva: 0x1B9B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D468, slot: 3, byte_offset: 24, target_rva: 0x69990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 0, byte_offset: 0, target_rva: 0x6A1A0, target_id: Some("?QueryInterface@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 1, byte_offset: 8, target_rva: 0x67590, target_id: Some("?AddRef@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 2, byte_offset: 16, target_rva: 0x6A5D0, target_id: Some("?Release@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 3, byte_offset: 24, target_rva: 0x69050, target_id: Some("?GetIids@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 4, byte_offset: 32, target_rva: 0x696E0, target_id: Some("?GetRuntimeClassName@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 5, byte_offset: 40, target_rva: 0x17780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 6, byte_offset: 48, target_rva: 0x68E20, target_id: Some("?GetAt@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetAt(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 7, byte_offset: 56, target_rva: 0x6B080, target_id: Some("?get_Size@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Size(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 8, byte_offset: 64, target_rva: 0x69A60, target_id: Some("?IndexOf@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 9, byte_offset: 72, target_rva: 0x69300, target_id: Some("?GetMany@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D488, slot: 10, byte_offset: 80, target_rva: 0x67380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D4E0, slot: 0, byte_offset: 0, target_rva: 0x1B7D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D4E0, slot: 1, byte_offset: 8, target_rva: 0x1B670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D4E0, slot: 2, byte_offset: 16, target_rva: 0x1B8D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D4E0, slot: 3, byte_offset: 24, target_rva: 0x698C0, target_id: Some("?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D500, slot: 0, byte_offset: 0, target_rva: 0x6A1E0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D500, slot: 1, byte_offset: 8, target_rva: 0x67610, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D500, slot: 2, byte_offset: 16, target_rva: 0x6A550, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D500, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D500, slot: 4, byte_offset: 32, target_rva: 0x67300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D528, slot: 0, byte_offset: 0, target_rva: 0x6A1C0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D528, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D528, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D528, slot: 3, byte_offset: 24, target_rva: 0x69F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D528, slot: 4, byte_offset: 32, target_rva: 0x67450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D550, slot: 0, byte_offset: 0, target_rva: 0x1B7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D550, slot: 1, byte_offset: 8, target_rva: 0x1B690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D550, slot: 2, byte_offset: 16, target_rva: 0x1B9F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D550, slot: 3, byte_offset: 24, target_rva: 0x69990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D570, slot: 0, byte_offset: 0, target_rva: 0x1B7D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D570, slot: 1, byte_offset: 8, target_rva: 0x1B670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D570, slot: 2, byte_offset: 16, target_rva: 0x1B990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D570, slot: 3, byte_offset: 24, target_rva: 0x698C0, target_id: Some("?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 0, byte_offset: 0, target_rva: 0x1B8B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 1, byte_offset: 8, target_rva: 0x1B6D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 2, byte_offset: 16, target_rva: 0x1B970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 3, byte_offset: 24, target_rva: 0x69770, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 4, byte_offset: 32, target_rva: 0x69600, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 5, byte_offset: 40, target_rva: 0x6A050, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 6, byte_offset: 48, target_rva: 0x6AE90, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 7, byte_offset: 56, target_rva: 0x6A5F0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D590, slot: 8, byte_offset: 64, target_rva: 0x68980, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 0, byte_offset: 0, target_rva: 0x6A190, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 1, byte_offset: 8, target_rva: 0x67590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 2, byte_offset: 16, target_rva: 0x6A3A0, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 3, byte_offset: 24, target_rva: 0x68FD0, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 4, byte_offset: 32, target_rva: 0x69680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 5, byte_offset: 40, target_rva: 0x69740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 6, byte_offset: 48, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 7, byte_offset: 56, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 8, byte_offset: 64, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 9, byte_offset: 72, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 10, byte_offset: 80, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 11, byte_offset: 88, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 12, byte_offset: 96, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 13, byte_offset: 104, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 14, byte_offset: 112, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 15, byte_offset: 120, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 16, byte_offset: 128, target_rva: 0x691B0, target_id: Some("?GetMany@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IVector_impl<struct HSTRING__*, 1>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 17, byte_offset: 136, target_rva: 0x6A7E0, target_id: Some("?ReplaceAll@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IVector_impl<struct HSTRING__*, 1>::ReplaceAll(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D5D8, slot: 18, byte_offset: 144, target_rva: 0x67270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D670, slot: 0, byte_offset: 0, target_rva: 0x6A1B0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D670, slot: 1, byte_offset: 8, target_rva: 0x675F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D670, slot: 2, byte_offset: 16, target_rva: 0x6A4E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D670, slot: 3, byte_offset: 24, target_rva: 0x18900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D670, slot: 4, byte_offset: 32, target_rva: 0x672B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D698, slot: 0, byte_offset: 0, target_rva: 0x6CF60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D698, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6A8, slot: 0, byte_offset: 0, target_rva: 0x6CF20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6A8, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6B8, slot: 0, byte_offset: 0, target_rva: 0x6CFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6B8, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6C8, slot: 0, byte_offset: 0, target_rva: 0x6F560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7D6C8, slot: 1, byte_offset: 8, target_rva: 0x70860, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
];

/// Reads a raw function pointer from an object's primary vftable.
///
/// # Safety
/// `object` must point to a live object with a readable primary vftable,
/// and `slot` must be valid for that concrete object. This function does
/// not invent or transmute a callable signature.
pub unsafe fn raw_object_slot(object: *const c_void, slot: usize) -> Option<*const ()> {
if object.is_null() { return None; }
let table = unsafe { *(object.cast::<*const *const ()>()) };
if table.is_null() { return None; }
let target = unsafe { *table.add(slot) };
(!target.is_null()).then_some(target)
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____base_bool___cdecl__void____uint64_t__void____uint64_t__unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_1_clone(this: *const c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 2: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_2_move_(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_3_destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_4_operator(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__WeakReferenceImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__WeakReferenceImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__WeakReferenceImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::WeakReferenceImpl::Resolve(struct _GUID const &, struct IInspectable * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__WeakReferenceImpl_vslot_3_Resolve(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__WeakReferenceImpl_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ObjBase_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ObjBase_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlTagPair::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlTagPair::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlNode::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlTagPair::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlTagPair::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlTagPair::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlTagPair::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlTagPair::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlTagPair_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlAttr::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlAttr::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlNode::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlAttr::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlAttr::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlAttr::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlAttr_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlNode::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlNode::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlNode::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlComment::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlComment::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlComment::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlComment_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlDocument::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlNode::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlNode::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlDocument::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlDocument::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlDocument::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlDocument::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlDocument::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlDocument_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlProcInst::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlNode::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlNode::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlProcInst::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlProcInst::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlProcInst::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlProcInst_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual class XmlNode * __cdecl XmlNode::getParent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_2_getParent(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual class XmlNodeSet * __cdecl XmlNode::getContents(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_4_getContents(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned short const * __cdecl XmlNode::getName(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_5_getName(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short const * __cdecl XmlNode::getValue(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_6_getValue(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual int __cdecl XmlNode::addContents(class XmlNodeSet *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_7_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual int __cdecl XmlNode::addContents(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_8_addContents(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual class XmlNode * __cdecl XmlText::syncParent(class XmlNode *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_9_syncParent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual class XmlNode * __cdecl XmlText::shallowCopy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_10_shallowCopy(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual int __cdecl XmlText::output(int (__cdecl *)(unsigned short const *))
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlText_vslot_11_output(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_3_GetIids(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_4_GetRuntimeClassName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_5_GetTrustLevel(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetAt(unsigned int, struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_6_GetAt(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::get_Size(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_7_get_Size(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetView(struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*> * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_8_GetView(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_9_IndexOf(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::SetAt(unsigned int, struct HSTRING__*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_10_SetAt(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 11: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::InsertAt(unsigned int, struct HSTRING__*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_11_InsertAt(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAt(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_12_RemoveAt(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Append(struct HSTRING__*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_13_Append(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAtEnd(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_14_RemoveAtEnd(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 15: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Clear(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_15_Clear(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 16: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_16_GetMany(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 17: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::ReplaceAll(unsigned int, struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_17_ReplaceAll(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_18_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_3_GetIids(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_4_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_5_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl Windows::Foundation::Collections::IVectorView_impl<struct HSTRING__*, 1>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_9_GetMany(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVectorView_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_6_First(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IWeakReferenceSource_vslot_3_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_5_MarshalInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_8_DisconnectObject_2(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IWeakReferenceSource_vslot_3_abi_equivalent_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_6_First_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_4_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_3_GetIids(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_4_GetRuntimeClassName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_5_GetTrustLevel(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl Windows::Foundation::Collections::IIterator_impl<struct HSTRING__*, 1>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_9_GetMany(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_2_Release_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_3_GetIids_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_4_GetRuntimeClassName_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_5_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Current(struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_6_get_Current(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_HasCurrent(unsigned char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_7_get_HasCurrent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::MoveNext(unsigned char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_8_MoveNext(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_9_GetMany_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__IIterator_struct_HSTRING_vslot_10_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_3_GetIids(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_4_GetRuntimeClassName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_5_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetAt(unsigned int, struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_6_GetAt(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Size(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_7_get_Size(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_8_IndexOf(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 9: public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_9_GetMany(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__SimpleVectorView_struct_HSTRING_____class_Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING________struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_XWinRT__IntVersionTag__0_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_IWeakReferenceSource_vslot_3_GetWeakReference(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_IWeakReference_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_IWeakReference_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_IWeakReference_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_IWeakReference_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_enum_Windows__ApplicationModel__ExtendedExecution__Foreground__ExtendedExecutionForegroundResult_vslot_4_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_IWeakReferenceSource_vslot_3_GetWeakReference_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_5_MarshalInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_8_DisconnectObject_3(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_3_GetIids(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_4_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_5_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl Windows::Foundation::Collections::IVector_impl<struct HSTRING__*, 1>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_16_GetMany(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 17: public: virtual long __cdecl Windows::Foundation::Collections::IVector_impl<struct HSTRING__*, 1>::ReplaceAll(unsigned int, struct HSTRING__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_17_ReplaceAll(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Windows__Foundation__Collections__IVector_struct_HSTRING______struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_18_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_4_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlParserState_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlParserState_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlInputBuffer_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlInputBuffer_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlStreamProcessor_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlStreamProcessor_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlNodeSet_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl ObjBase::release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn XmlNodeSet_vslot_1_release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

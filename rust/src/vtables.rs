//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)>::`vftable'", rva: 0x6D310, first_slot: 0, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::`vftable'", rva: 0x6D338, first_slot: 5, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::Details::WeakReferenceImpl::`vftable'", rva: 0x6D360, first_slot: 10, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ObjBase::`vftable'", rva: 0x6D388, first_slot: 15, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlTagPair::`vftable'", rva: 0x6D398, first_slot: 17, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlAttr::`vftable'", rva: 0x6D3F8, first_slot: 29, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlComment::`vftable'", rva: 0x6D458, first_slot: 41, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlProcInst::`vftable'", rva: 0x6D4B8, first_slot: 53, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlDocument::`vftable'", rva: 0x6D518, first_slot: 65, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const XmlText::`vftable'", rva: 0x6D578, first_slot: 77, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x78F10, first_slot: 89, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'", rva: 0x78F58, first_slot: 98, slot_count: 24, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x79018, first_slot: 122, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>'}", rva: 0x79050, first_slot: 129, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>::`vftable'", rva: 0x79078, first_slot: 134, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'", rva: 0x79098, first_slot: 138, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x790F0, first_slot: 149, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x79150, first_slot: 161, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x79170, first_slot: 165, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x791A8, first_slot: 172, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x791F0, first_slot: 181, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >'}", rva: 0x79210, first_slot: 185, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncActionCompletedHandler'}", rva: 0x79248, first_slot: 192, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::FtmBase::`vftable'", rva: 0x79270, first_slot: 197, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::`vftable'{for `Windows::Foundation::Collections::IIterator<struct HSTRING__*>'}", rva: 0x792B8, first_slot: 206, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Windows::Foundation::Collections::IIterator<struct HSTRING__*>'}", rva: 0x79310, first_slot: 217, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `IWeakReferenceSource'}", rva: 0x79368, first_slot: 228, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'", rva: 0x79388, first_slot: 232, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct IWeakReferenceSource>'}", rva: 0x793E0, first_slot: 243, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct IWeakReference>::`vftable'", rva: 0x79400, first_slot: 247, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::`vftable'{for `IWeakReferenceSource'}", rva: 0x79450, first_slot: 257, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, struct IWeakReferenceSource>'}", rva: 0x79470, first_slot: 261, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x79490, first_slot: 265, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::`vftable'", rva: 0x794D8, first_slot: 274, slot_count: 19, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::`vftable'{for `Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>'}", rva: 0x79570, first_slot: 293, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const XmlParserState::`vftable'", rva: 0x79598, first_slot: 298, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlInputBuffer::`vftable'", rva: 0x795A8, first_slot: 300, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlStreamProcessor::`vftable'", rva: 0x795B8, first_slot: 302, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const XmlNodeSet::`vftable'", rva: 0x795C8, first_slot: 304, slot_count: 2, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x6D310, slot: 0, byte_offset: 0, target_rva: 0x1EE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D310, slot: 1, byte_offset: 8, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D310, slot: 2, byte_offset: 16, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D310, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D310, slot: 4, byte_offset: 32, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D338, slot: 0, byte_offset: 0, target_rva: 0x1EE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D338, slot: 1, byte_offset: 8, target_rva: 0x219E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D338, slot: 2, byte_offset: 16, target_rva: 0x219E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D338, slot: 3, byte_offset: 24, target_rva: 0x19F40, target_id: Some("?destroy@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D338, slot: 4, byte_offset: 32, target_rva: 0x1EDA0, target_id: Some("??R?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAA_N$$QEAPEAX$$QEA_K01$$QEAI@Z"), target_name: Some("public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D360, slot: 0, byte_offset: 0, target_rva: 0x66A30, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D360, slot: 1, byte_offset: 8, target_rva: 0x64480, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D360, slot: 2, byte_offset: 16, target_rva: 0x66D40, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D360, slot: 3, byte_offset: 24, target_rva: 0x671D0, target_id: Some("?Resolve@WeakReferenceImpl@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAUIInspectable@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::WeakReferenceImpl::Resolve(struct _GUID const &, struct IInspectable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D360, slot: 4, byte_offset: 32, target_rva: 0x64350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D388, slot: 0, byte_offset: 0, target_rva: 0x68A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D388, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 0, byte_offset: 0, target_rva: 0x6AE40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 3, byte_offset: 24, target_rva: 0x19FF0, target_id: Some("?getType@XmlTagPair@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlTagPair::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 4, byte_offset: 32, target_rva: 0x19F90, target_id: Some("?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlTagPair::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 5, byte_offset: 40, target_rva: 0x19F80, target_id: Some("?getName@XmlTagPair@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlTagPair::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 6, byte_offset: 48, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 7, byte_offset: 56, target_rva: 0x6B070, target_id: Some("?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 8, byte_offset: 64, target_rva: 0x6AF60, target_id: Some("?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 9, byte_offset: 72, target_rva: 0x6BDF0, target_id: Some("?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlTagPair::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 10, byte_offset: 80, target_rva: 0x6B930, target_id: Some("?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlTagPair::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D398, slot: 11, byte_offset: 88, target_rva: 0x6B590, target_id: Some("?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlTagPair::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 0, byte_offset: 0, target_rva: 0x6ABF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 3, byte_offset: 24, target_rva: 0x19FB0, target_id: Some("?getType@XmlAttr@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlAttr::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 4, byte_offset: 32, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 5, byte_offset: 40, target_rva: 0x19F80, target_id: Some("?getName@XmlAttr@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlAttr::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 6, byte_offset: 48, target_rva: 0x19F90, target_id: Some("?getValue@XmlAttr@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlAttr::getValue(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 7, byte_offset: 56, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 8, byte_offset: 64, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 9, byte_offset: 72, target_rva: 0x6B9F0, target_id: Some("?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlAttr::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 10, byte_offset: 80, target_rva: 0x6B750, target_id: Some("?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlAttr::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D3F8, slot: 11, byte_offset: 88, target_rva: 0x6B3A0, target_id: Some("?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlAttr::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 0, byte_offset: 0, target_rva: 0x6AC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 3, byte_offset: 24, target_rva: 0x19FC0, target_id: Some("?getType@XmlComment@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlComment::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 4, byte_offset: 32, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 5, byte_offset: 40, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 6, byte_offset: 48, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 7, byte_offset: 56, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 8, byte_offset: 64, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 9, byte_offset: 72, target_rva: 0x6BAE0, target_id: Some("?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlComment::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 10, byte_offset: 80, target_rva: 0x6B800, target_id: Some("?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlComment::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D458, slot: 11, byte_offset: 88, target_rva: 0x6B430, target_id: Some("?output@XmlComment@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlComment::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 0, byte_offset: 0, target_rva: 0x6ADB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 3, byte_offset: 24, target_rva: 0x19FE0, target_id: Some("?getType@XmlProcInst@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlProcInst::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 4, byte_offset: 32, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 5, byte_offset: 40, target_rva: 0x19F80, target_id: Some("?getName@XmlProcInst@@UEAAPEBGXZ"), target_name: Some("public: virtual unsigned short const * __cdecl XmlProcInst::getName(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 6, byte_offset: 48, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 7, byte_offset: 56, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 8, byte_offset: 64, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 9, byte_offset: 72, target_rva: 0x6BD00, target_id: Some("?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlProcInst::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 10, byte_offset: 80, target_rva: 0x6B880, target_id: Some("?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlProcInst::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D4B8, slot: 11, byte_offset: 88, target_rva: 0x6B500, target_id: Some("?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlProcInst::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 0, byte_offset: 0, target_rva: 0x6ACF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 3, byte_offset: 24, target_rva: 0x19FD0, target_id: Some("?getType@XmlDocument@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlDocument::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 4, byte_offset: 32, target_rva: 0x19F80, target_id: Some("?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ"), target_name: Some("public: virtual class XmlNodeSet * __cdecl XmlDocument::getContents(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 5, byte_offset: 40, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 6, byte_offset: 48, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 7, byte_offset: 56, target_rva: 0x6AF50, target_id: Some("?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::addContents(class XmlNodeSet *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 8, byte_offset: 64, target_rva: 0x6AF40, target_id: Some("?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::addContents(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 9, byte_offset: 72, target_rva: 0x6BB70, target_id: Some("?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlDocument::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 10, byte_offset: 80, target_rva: 0x6B870, target_id: Some("?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlDocument::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D518, slot: 11, byte_offset: 88, target_rva: 0x6B4A0, target_id: Some("?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlDocument::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 0, byte_offset: 0, target_rva: 0x6AED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 2, byte_offset: 16, target_rva: 0x19FA0, target_id: Some("?getParent@XmlNode@@UEAAPEAV1@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlNode::getParent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 3, byte_offset: 24, target_rva: 0x1A000, target_id: Some("?getType@XmlText@@UEAA?AW4_XML_TYPE@@XZ"), target_name: Some("public: virtual enum _XML_TYPE __cdecl XmlText::getType(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 4, byte_offset: 32, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 5, byte_offset: 40, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 6, byte_offset: 48, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 7, byte_offset: 56, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 8, byte_offset: 64, target_rva: 0x19F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 9, byte_offset: 72, target_rva: 0x6BF00, target_id: Some("?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z"), target_name: Some("public: virtual class XmlNode * __cdecl XmlText::syncParent(class XmlNode *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 10, byte_offset: 80, target_rva: 0x6B980, target_id: Some("?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ"), target_name: Some("public: virtual class XmlNode * __cdecl XmlText::shallowCopy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6D578, slot: 11, byte_offset: 88, target_rva: 0x6B730, target_id: Some("?output@XmlText@@UEAAHP6AHPEBG@Z@Z"), target_name: Some("public: virtual int __cdecl XmlText::output(int (__cdecl *)(unsigned short const *))"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 0, byte_offset: 0, target_rva: 0x24450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 1, byte_offset: 8, target_rva: 0x24370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 2, byte_offset: 16, target_rva: 0x244C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 3, byte_offset: 24, target_rva: 0x65EB0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 4, byte_offset: 32, target_rva: 0x65D60, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 5, byte_offset: 40, target_rva: 0x66790, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 6, byte_offset: 48, target_rva: 0x67600, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 7, byte_offset: 56, target_rva: 0x66DD0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F10, slot: 8, byte_offset: 64, target_rva: 0x65430, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 0, byte_offset: 0, target_rva: 0x668C0, target_id: Some("?QueryInterface@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 1, byte_offset: 8, target_rva: 0x64410, target_id: Some("?AddRef@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 2, byte_offset: 16, target_rva: 0x66DC0, target_id: Some("?Release@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 3, byte_offset: 24, target_rva: 0x657C0, target_id: Some("?GetIids@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 4, byte_offset: 32, target_rva: 0x65E50, target_id: Some("?GetRuntimeClassName@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 5, byte_offset: 40, target_rva: 0x19F70, target_id: Some("?GetTrustLevel@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAW4TrustLevel@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 6, byte_offset: 48, target_rva: 0x65680, target_id: Some("?GetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetAt(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 7, byte_offset: 56, target_rva: 0x67840, target_id: Some("?get_Size@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::get_Size(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 8, byte_offset: 64, target_rva: 0x65F10, target_id: Some("?GetView@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IVectorView@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetView(struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 9, byte_offset: 72, target_rva: 0x66200, target_id: Some("?IndexOf@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 10, byte_offset: 80, target_rva: 0x67470, target_id: Some("?SetAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::SetAt(unsigned int, struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 11, byte_offset: 88, target_rva: 0x66440, target_id: Some("?InsertAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::InsertAt(unsigned int, struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 12, byte_offset: 96, target_rva: 0x66E00, target_id: Some("?RemoveAt@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAt(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 13, byte_offset: 104, target_rva: 0x64490, target_id: Some("?Append@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Append(struct HSTRING__*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 14, byte_offset: 112, target_rva: 0x66E10, target_id: Some("?RemoveAtEnd@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::RemoveAtEnd(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 15, byte_offset: 120, target_rva: 0x64500, target_id: Some("?Clear@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::Clear(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 16, byte_offset: 128, target_rva: 0x65B60, target_id: Some("?GetMany@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 17, byte_offset: 136, target_rva: 0x66FD0, target_id: Some("?ReplaceAll@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::ReplaceAll(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 18, byte_offset: 144, target_rva: 0x64190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 19, byte_offset: 152, target_rva: 0x66A00, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 20, byte_offset: 160, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 21, byte_offset: 168, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 22, byte_offset: 176, target_rva: 0x666C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78F58, slot: 23, byte_offset: 184, target_rva: 0x64200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 0, byte_offset: 0, target_rva: 0x24430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 1, byte_offset: 8, target_rva: 0x24360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 2, byte_offset: 16, target_rva: 0x244B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 3, byte_offset: 24, target_rva: 0x24390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 4, byte_offset: 32, target_rva: 0x243A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 5, byte_offset: 40, target_rva: 0x243D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79018, slot: 6, byte_offset: 48, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79050, slot: 0, byte_offset: 0, target_rva: 0x66A10, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79050, slot: 1, byte_offset: 8, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79050, slot: 2, byte_offset: 16, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79050, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79050, slot: 4, byte_offset: 32, target_rva: 0x64070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79078, slot: 0, byte_offset: 0, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79078, slot: 1, byte_offset: 8, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79078, slot: 2, byte_offset: 16, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79078, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 0, byte_offset: 0, target_rva: 0x66960, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 1, byte_offset: 8, target_rva: 0x64410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 2, byte_offset: 16, target_rva: 0x66C50, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 3, byte_offset: 24, target_rva: 0x65840, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVectorView@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVectorView<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 4, byte_offset: 32, target_rva: 0x65DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 5, byte_offset: 40, target_rva: 0x65E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 6, byte_offset: 48, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 7, byte_offset: 56, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 8, byte_offset: 64, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 9, byte_offset: 72, target_rva: 0x65980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 10, byte_offset: 80, target_rva: 0x64030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 0, byte_offset: 0, target_rva: 0x24410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 1, byte_offset: 8, target_rva: 0x24360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 2, byte_offset: 16, target_rva: 0x24510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 3, byte_offset: 24, target_rva: 0x24380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 4, byte_offset: 32, target_rva: 0x243C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 5, byte_offset: 40, target_rva: 0x243E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 6, byte_offset: 48, target_rva: 0x654B0, target_id: Some("?First@?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 7, byte_offset: 56, target_rva: 0x66A20, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 8, byte_offset: 64, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 9, byte_offset: 72, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 10, byte_offset: 80, target_rva: 0x666C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790F0, slot: 11, byte_offset: 88, target_rva: 0x642E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79150, slot: 0, byte_offset: 0, target_rva: 0x24400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79150, slot: 1, byte_offset: 8, target_rva: 0x24350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79150, slot: 2, byte_offset: 16, target_rva: 0x24480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79150, slot: 3, byte_offset: 24, target_rva: 0x660A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 0, byte_offset: 0, target_rva: 0x24410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 1, byte_offset: 8, target_rva: 0x24360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 2, byte_offset: 16, target_rva: 0x24490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 3, byte_offset: 24, target_rva: 0x24380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 4, byte_offset: 32, target_rva: 0x243A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 5, byte_offset: 40, target_rva: 0x243D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79170, slot: 6, byte_offset: 48, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 0, byte_offset: 0, target_rva: 0x24440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 1, byte_offset: 8, target_rva: 0x24370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 2, byte_offset: 16, target_rva: 0x244C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 3, byte_offset: 24, target_rva: 0x65EB0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 4, byte_offset: 32, target_rva: 0x65D60, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 5, byte_offset: 40, target_rva: 0x66790, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 6, byte_offset: 48, target_rva: 0x67600, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 7, byte_offset: 56, target_rva: 0x66DD0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791A8, slot: 8, byte_offset: 64, target_rva: 0x65430, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 0, byte_offset: 0, target_rva: 0x24420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 1, byte_offset: 8, target_rva: 0x24350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 2, byte_offset: 16, target_rva: 0x244A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 3, byte_offset: 24, target_rva: 0x660A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 0, byte_offset: 0, target_rva: 0x24430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 1, byte_offset: 8, target_rva: 0x24360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 2, byte_offset: 16, target_rva: 0x244F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 3, byte_offset: 24, target_rva: 0x24390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 4, byte_offset: 32, target_rva: 0x243B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 5, byte_offset: 40, target_rva: 0x243E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79210, slot: 6, byte_offset: 48, target_rva: 0x65460, target_id: Some("?First@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAU?$IIterator@PEAUHSTRING__@@@345@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::First(struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79248, slot: 0, byte_offset: 0, target_rva: 0x66A20, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIAsyncActionCompletedHandler@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79248, slot: 1, byte_offset: 8, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79248, slot: 2, byte_offset: 16, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79248, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79248, slot: 4, byte_offset: 32, target_rva: 0x64070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 0, byte_offset: 0, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 1, byte_offset: 8, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 2, byte_offset: 16, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 3, byte_offset: 24, target_rva: 0x65EB0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 4, byte_offset: 32, target_rva: 0x65D60, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 5, byte_offset: 40, target_rva: 0x66790, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 6, byte_offset: 48, target_rva: 0x67600, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 7, byte_offset: 56, target_rva: 0x66DD0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79270, slot: 8, byte_offset: 64, target_rva: 0x65430, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 0, byte_offset: 0, target_rva: 0x668B0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 1, byte_offset: 8, target_rva: 0x643B0, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 2, byte_offset: 16, target_rva: 0x66B30, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 3, byte_offset: 24, target_rva: 0x65750, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 4, byte_offset: 32, target_rva: 0x65DC0, target_id: Some("?GetRuntimeClassName@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 5, byte_offset: 40, target_rva: 0x65E80, target_id: Some("?GetTrustLevel@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAW4TrustLevel@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetTrustLevel(enum TrustLevel *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 6, byte_offset: 48, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 7, byte_offset: 56, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 8, byte_offset: 64, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 9, byte_offset: 72, target_rva: 0x65970, target_id: Some("?GetMany@?$IIterator_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IIterator_impl<struct HSTRING__*, 1>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x792B8, slot: 10, byte_offset: 80, target_rva: 0x63FF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 0, byte_offset: 0, target_rva: 0x668B0, target_id: Some("?QueryInterface@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 1, byte_offset: 8, target_rva: 0x643B0, target_id: Some("?AddRef@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 2, byte_offset: 16, target_rva: 0x66DA0, target_id: Some("?Release@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 3, byte_offset: 24, target_rva: 0x65750, target_id: Some("?GetIids@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 4, byte_offset: 32, target_rva: 0x65DF0, target_id: Some("?GetRuntimeClassName@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 5, byte_offset: 40, target_rva: 0x19F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 6, byte_offset: 48, target_rva: 0x67720, target_id: Some("?get_Current@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Current(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 7, byte_offset: 56, target_rva: 0x67770, target_id: Some("?get_HasCurrent@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_HasCurrent(unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 8, byte_offset: 64, target_rva: 0x667F0, target_id: Some("?MoveNext@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::MoveNext(unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 9, byte_offset: 72, target_rva: 0x65990, target_id: Some("?GetMany@?$SimpleVectorIterator@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorIterator<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79310, slot: 10, byte_offset: 80, target_rva: 0x640F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 0, byte_offset: 0, target_rva: 0x24420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 1, byte_offset: 8, target_rva: 0x24350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 2, byte_offset: 16, target_rva: 0x244E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 3, byte_offset: 24, target_rva: 0x660A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 0, byte_offset: 0, target_rva: 0x66960, target_id: Some("?QueryInterface@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 1, byte_offset: 8, target_rva: 0x64410, target_id: Some("?AddRef@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 2, byte_offset: 16, target_rva: 0x66DB0, target_id: Some("?Release@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 3, byte_offset: 24, target_rva: 0x65840, target_id: Some("?GetIids@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 4, byte_offset: 32, target_rva: 0x65E20, target_id: Some("?GetRuntimeClassName@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetRuntimeClassName(struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 5, byte_offset: 40, target_rva: 0x19F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 6, byte_offset: 48, target_rva: 0x65620, target_id: Some("?GetAt@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetAt(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 7, byte_offset: 56, target_rva: 0x677F0, target_id: Some("?get_Size@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::get_Size(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 8, byte_offset: 64, target_rva: 0x66180, target_id: Some("?IndexOf@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJPEAUHSTRING__@@PEAIPEAE@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::IndexOf(struct HSTRING__*, unsigned int *, unsigned char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 9, byte_offset: 72, target_rva: 0x65AD0, target_id: Some("?GetMany@?$SimpleVectorView@PEAUHSTRING__@@V?$Vector@PEAUHSTRING__@@U?$DefaultEqualityPredicate@PEAUHSTRING__@@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@U?$DefaultVectorOptions@PEAUHSTRING__@@@3456@@Internal@Collections@Foundation@Windows@@U?$DefaultLifetimeTraits@PEAUHSTRING__@@@3456@UIntVersionTag@XWinRT@@$0A@@Internal@Collections@Foundation@Windows@@UEAAJIIPEAPEAUHSTRING__@@PEAI@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::Internal::SimpleVectorView<struct HSTRING__*, class Windows::Foundation::Collections::Internal::Vector<struct HSTRING__*, struct Windows::Foundation::Collections::Internal::DefaultEqualityPredicate<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct Windows::Foundation::Collections::Internal::DefaultVectorOptions<struct HSTRING__*> >, struct Windows::Foundation::Collections::Internal::DefaultLifetimeTraits<struct HSTRING__*>, struct XWinRT::IntVersionTag, 0>::GetMany(unsigned int, unsigned int, struct HSTRING__* *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79388, slot: 10, byte_offset: 80, target_rva: 0x64140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x793E0, slot: 0, byte_offset: 0, target_rva: 0x243F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x793E0, slot: 1, byte_offset: 8, target_rva: 0x24340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x793E0, slot: 2, byte_offset: 16, target_rva: 0x24470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x793E0, slot: 3, byte_offset: 24, target_rva: 0x65FD0, target_id: Some("?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 0, byte_offset: 0, target_rva: 0x66A30, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 1, byte_offset: 8, target_rva: 0x64480, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 2, byte_offset: 16, target_rva: 0x66D40, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@UIWeakReference@@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct IWeakReference>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 4, byte_offset: 32, target_rva: 0x640C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 5, byte_offset: 40, target_rva: 0x66A10, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@W4ExtendedExecutionForegroundResult@Foreground@ExtendedExecution@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 6, byte_offset: 48, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 7, byte_offset: 56, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 8, byte_offset: 64, target_rva: 0x666C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79400, slot: 9, byte_offset: 72, target_rva: 0x64270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79450, slot: 0, byte_offset: 0, target_rva: 0x24400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79450, slot: 1, byte_offset: 8, target_rva: 0x24350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79450, slot: 2, byte_offset: 16, target_rva: 0x24500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79450, slot: 3, byte_offset: 24, target_rva: 0x660A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79470, slot: 0, byte_offset: 0, target_rva: 0x243F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79470, slot: 1, byte_offset: 8, target_rva: 0x24340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79470, slot: 2, byte_offset: 16, target_rva: 0x244D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79470, slot: 3, byte_offset: 24, target_rva: 0x65FD0, target_id: Some("?GetWeakReference@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IIterator@PEAUHSTRING__@@@Collections@Foundation@Windows@@@Details@WRL@Microsoft@@UEAAJPEAPEAUIWeakReference@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IIterator<struct HSTRING__*> >::GetWeakReference(struct IWeakReference * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 0, byte_offset: 0, target_rva: 0x24460, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 1, byte_offset: 8, target_rva: 0x24370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 2, byte_offset: 16, target_rva: 0x244C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 3, byte_offset: 24, target_rva: 0x65EB0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 4, byte_offset: 32, target_rva: 0x65D60, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 5, byte_offset: 40, target_rva: 0x66790, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 6, byte_offset: 48, target_rva: 0x67600, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 7, byte_offset: 56, target_rva: 0x66DD0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79490, slot: 8, byte_offset: 64, target_rva: 0x65430, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 0, byte_offset: 0, target_rva: 0x668C0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 1, byte_offset: 8, target_rva: 0x64410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 2, byte_offset: 16, target_rva: 0x66BC0, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 3, byte_offset: 24, target_rva: 0x657C0, target_id: Some("?GetIids@?$RuntimeClassImpl@U?$RuntimeClassFlags@$00@WRL@Microsoft@@$00$00$0A@U?$IVector@PEAUHSTRING__@@@Collections@Foundation@Windows@@U?$IIterable@PEAUHSTRING__@@@567@@Details@WRL@Microsoft@@UEAAJPEAKPEAPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<1>, 1, 1, 0, struct Windows::Foundation::Collections::IVector<struct HSTRING__*>, struct Windows::Foundation::Collections::IIterable<struct HSTRING__*> >::GetIids(unsigned long *, struct _GUID * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 4, byte_offset: 32, target_rva: 0x65DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 5, byte_offset: 40, target_rva: 0x65E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 6, byte_offset: 48, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 7, byte_offset: 56, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 8, byte_offset: 64, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 9, byte_offset: 72, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 10, byte_offset: 80, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 11, byte_offset: 88, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 12, byte_offset: 96, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 13, byte_offset: 104, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 14, byte_offset: 112, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 15, byte_offset: 120, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 16, byte_offset: 128, target_rva: 0x65980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 17, byte_offset: 136, target_rva: 0x66FC0, target_id: Some("?ReplaceAll@?$IVector_impl@PEAUHSTRING__@@$00@Collections@Foundation@Windows@@UEAAJIPEAPEAUHSTRING__@@@Z"), target_name: Some("public: virtual long __cdecl Windows::Foundation::Collections::IVector_impl<struct HSTRING__*, 1>::ReplaceAll(unsigned int, struct HSTRING__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794D8, slot: 18, byte_offset: 144, target_rva: 0x64030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79570, slot: 0, byte_offset: 0, target_rva: 0x66A00, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$IAsyncOperationCompletedHandler@PEAVRestrictedAppContainer@Core@ApplicationModel@Windows@@@Foundation@Windows@@VFtmBase@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79570, slot: 1, byte_offset: 8, target_rva: 0x64470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79570, slot: 2, byte_offset: 16, target_rva: 0x66CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79570, slot: 3, byte_offset: 24, target_rva: 0x1DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79570, slot: 4, byte_offset: 32, target_rva: 0x64070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79598, slot: 0, byte_offset: 0, target_rva: 0x68AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79598, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795A8, slot: 0, byte_offset: 0, target_rva: 0x68A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795A8, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795B8, slot: 0, byte_offset: 0, target_rva: 0x68B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795B8, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795C8, slot: 0, byte_offset: 0, target_rva: 0x6AD50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795C8, slot: 1, byte_offset: 8, target_rva: 0x6BF90, target_id: Some("?release@ObjBase@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl ObjBase::release(void)"), ambiguous: false, this_adjustment: None },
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

/// Slot 19: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<class Windows::ApplicationModel::Core::RestrictedAppContainer *>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__Collections__Internal__Vector_struct_HSTRING_____struct_Windows__Foundation__Collections__Internal__DefaultEqualityPredicate_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultLifetimeTraits_struct_HSTRING______struct_Windows__Foundation__Collections__Internal__DefaultVectorOptions_struct_HSTRING_vslot_19_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncActionCompletedHandler, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_1___1__struct_Windows__Foundation__Collections__IIterable_struct_HSTRING_vslot_7_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn Windows__Foundation__IAsyncActionCompletedHandler_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Windows::Foundation::IAsyncOperationCompletedHandler<enum Windows::ApplicationModel::ExtendedExecution::Foreground::ExtendedExecutionForegroundResult>, class Microsoft::WRL::FtmBase>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_IWeakReference_vslot_5_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn Windows__Foundation__IAsyncOperationCompletedHandler_class_Windows__ApplicationModel__Core__RestrictedAppContainer_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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

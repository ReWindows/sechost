#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 11 member(s).
class IsolationContainer {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddConsumerCapability@IsolationContainer@@QEAA_NPEBVCapability@@_K@Z
    bool AddConsumerCapability(Capability const *, uint64_t);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetConsumesCapabilities@IsolationContainer@@QEBA_N_KPEAPEAU_SID_AND_ATTRIBUTES@@PEAKPEA_N@Z
    bool GetConsumesCapabilities(uint64_t, _SID_AND_ATTRIBUTES * *, unsigned long *, bool *) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMitigationPolicy@IsolationContainer@@QEBA_N_KPEAU_PS_MITIGATION_OPTIONS_MAP@@PEAU_WIN32K_SYSCALL_FILTER@@@Z
    bool GetMitigationPolicy(uint64_t, _PS_MITIGATION_OPTIONS_MAP *, _WIN32K_SYSCALL_FILTER *) const;
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0IsolationContainer@@QEAA@AEBV0@@Z
    IsolationContainer(IsolationContainer const &);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0IsolationContainer@@QEAA@XZ
    IsolationContainer();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1IsolationContainer@@QEAA@XZ
    ~IsolationContainer();
private:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPackageCapabilitySid@IsolationContainer@@AEBA_NPEAPEAX@Z
    bool GetPackageCapabilitySid(void * *) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMitigationOption@IsolationContainer@@CA_NEW4_PS_MITIGATION_OPTION@@_NPEAU_PS_MITIGATION_OPTIONS_MAP@@@Z
    static bool SetMitigationOption(unsigned char, int, bool, _PS_MITIGATION_OPTIONS_MAP *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMitigationOptionAdditionalOption@IsolationContainer@@AEBA_NW4OptionIds@@W4_PS_MITIGATION_OPTION@@_KPEAU_PS_MITIGATION_OPTIONS_MAP@@@Z
    bool SetMitigationOptionAdditionalOption(int, int, uint64_t, _PS_MITIGATION_OPTIONS_MAP *) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMitigationOptionIfConfigured@IsolationContainer@@AEBA_NW4OptionIds@@W4_PS_MITIGATION_OPTION@@_KPEAU_PS_MITIGATION_OPTIONS_MAP@@@Z
    bool SetMitigationOptionIfConfigured(int, int, uint64_t, _PS_MITIGATION_OPTIONS_MAP *) const;
};

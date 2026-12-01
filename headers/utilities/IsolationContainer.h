#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 5 member(s).
class IsolationContainer {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetConsumesCapabilities@IsolationContainer@@QEBA_N_KPEAPEAU_SID_AND_ATTRIBUTES@@PEAKPEA_N@Z
    bool GetConsumesCapabilities(uint64_t, _SID_AND_ATTRIBUTES * *, unsigned long *, bool *) const;
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0IsolationContainer@@QEAA@AEBV0@@Z
    IsolationContainer(IsolationContainer const &);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0IsolationContainer@@QEAA@XZ
    IsolationContainer();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1IsolationContainer@@QEAA@XZ
    ~IsolationContainer();
};

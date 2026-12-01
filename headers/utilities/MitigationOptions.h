#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 3 member(s).
class MitigationOptions {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CombinedOptionState@MitigationOptions@@QEBAEW4OptionIds@@_K@Z
    unsigned char CombinedOptionState(int, uint64_t) const;
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0MitigationOptions@@QEAA@AEBV0@@Z
    MitigationOptions(MitigationOptions const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?OptionState@MitigationOptions@@QEBAEW4OptionIds@@_K@Z
    unsigned char OptionState(int, uint64_t) const;
};

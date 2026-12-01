#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 2 member(s).
class ETWP_BUFFER_QUEUE {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0ETWP_BUFFER_QUEUE@@QEAA@XZ
    ETWP_BUFFER_QUEUE();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Pop@ETWP_BUFFER_QUEUE@@QEAAPEBU_WMI_BUFFER_HEADER@@XZ
    _WMI_BUFFER_HEADER const * Pop();
};

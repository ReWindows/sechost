#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 6 member(s).
class XmlStreamProcessor {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?construct@XmlStreamProcessor@@SAPEAV1@P6AHPEAVObjBase@@PEAVXmlNode@@@Z0H@Z
    static XmlStreamProcessor * construct(int ( *)(ObjBase *, XmlNode *), ObjBase *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?processBuffer@XmlStreamProcessor@@QEAAHPEBGK@Z
    int processBuffer(unsigned short const *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?retrieveDocument@XmlStreamProcessor@@QEAAPEAVXmlDocument@@XZ
    XmlDocument * retrieveDocument();
protected:
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlStreamProcessor@@MEAA@XZ
    virtual ~XmlStreamProcessor();
};

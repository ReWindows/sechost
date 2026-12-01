#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 8 member(s).
class XmlNodeSet {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?addNode@XmlNodeSet@@QEAAHPEAVXmlNode@@@Z
    int addNode(XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?addNodeSet@XmlNodeSet@@QEAAHPEAV1@@Z
    int addNodeSet(XmlNodeSet *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?iteratorNext@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
    XmlNode * iteratorNext(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?iteratorReset@XmlNodeSet@@QEAAPEAVXmlNode@@PEAPEAX@Z
    XmlNode * iteratorReset(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlNodeSet@@QEAAPEAV1@PEAVXmlNode@@@Z
    XmlNodeSet * syncParent(XmlNode *);
private:
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlNodeSet@@EEAA@XZ
    virtual ~XmlNodeSet();
};

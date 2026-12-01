#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 6 member(s).
class XmlNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlNode@@UEAAHPEAV1@@Z
    virtual int addContents(XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlNode@@UEAAHPEAVXmlNodeSet@@@Z
    virtual int addContents(XmlNodeSet *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getContents@XmlNode@@UEAAPEAVXmlNodeSet@@XZ
    virtual XmlNodeSet * getContents();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getName@XmlNode@@UEAAPEBGXZ
    virtual unsigned short const * getName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getParent@XmlNode@@UEAAPEAV1@XZ
    virtual XmlNode * getParent();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getValue@XmlNode@@UEAAPEBGXZ
    virtual unsigned short const * getValue();
};

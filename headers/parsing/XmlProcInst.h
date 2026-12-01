#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 9 member(s).
class XmlProcInst {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getName@XmlProcInst@@UEAAPEBGXZ
    virtual unsigned short const * getName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlProcInst@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlProcInst@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlProcInst@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlProcInst@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlProcInst@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlProcInst@@UEAA@XZ
    virtual ~XmlProcInst();
};

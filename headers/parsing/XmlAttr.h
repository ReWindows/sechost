#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 10 member(s).
class XmlAttr {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getName@XmlAttr@@UEAAPEBGXZ
    virtual unsigned short const * getName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlAttr@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getValue@XmlAttr@@UEAAPEBGXZ
    virtual unsigned short const * getValue();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlAttr@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlAttr@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlAttr@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlAttr@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlAttr@@UEAA@XZ
    virtual ~XmlAttr();
};

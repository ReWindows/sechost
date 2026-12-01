#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 8 member(s).
class XmlComment {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlComment@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlComment@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlComment@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlComment@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlComment@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlComment@@UEAA@XZ
    virtual ~XmlComment();
};

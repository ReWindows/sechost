#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 8 member(s).
class XmlText {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlText@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlText@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlText@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlText@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlText@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlText@@UEAA@XZ
    virtual ~XmlText();
};

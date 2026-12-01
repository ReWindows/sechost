#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 12 member(s).
class XmlDocument {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlDocument@@UEAAHPEAVXmlNode@@@Z
    virtual int addContents(XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlDocument@@UEAAHPEAVXmlNodeSet@@@Z
    virtual int addContents(XmlNodeSet *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?construct@XmlDocument@@SAPEAV1@XZ
    static XmlDocument * construct();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getContents@XmlDocument@@UEAAPEAVXmlNodeSet@@XZ
    virtual XmlNodeSet * getContents();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlDocument@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlDocument@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlDocument@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *, int ( *)(ObjBase *, XmlNode *), ObjBase *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlDocument@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlDocument@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlDocument@@UEAA@XZ
    virtual ~XmlDocument();
};

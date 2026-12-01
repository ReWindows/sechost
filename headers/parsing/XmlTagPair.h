#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 13 member(s).
class XmlTagPair {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlTagPair@@UEAAHPEAVXmlNode@@@Z
    virtual int addContents(XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?addContents@XmlTagPair@@UEAAHPEAVXmlNodeSet@@@Z
    virtual int addContents(XmlNodeSet *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?construct@XmlTagPair@@SAPEAV1@PEAG@Z
    static XmlTagPair * construct(unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getContents@XmlTagPair@@UEAAPEAVXmlNodeSet@@XZ
    virtual XmlNodeSet * getContents();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getName@XmlTagPair@@UEAAPEBGXZ
    virtual unsigned short const * getName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getType@XmlTagPair@@UEAA?AW4_XML_TYPE@@XZ
    virtual int getType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?output@XmlTagPair@@UEAAHP6AHPEBG@Z@Z
    virtual int output(int ( *)(unsigned short const *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?parsePassive@XmlTagPair@@SAHPEAVXmlInputBuffer@@PEAVXmlParserState@@P6AHPEAVObjBase@@PEAVXmlNode@@@Z2@Z
    static int parsePassive(XmlInputBuffer *, XmlParserState *, int ( *)(ObjBase *, XmlNode *), ObjBase *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?shallowCopy@XmlTagPair@@UEAAPEAVXmlNode@@XZ
    virtual XmlNode * shallowCopy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?syncParent@XmlTagPair@@UEAAPEAVXmlNode@@PEAV2@@Z
    virtual XmlNode * syncParent(XmlNode *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlTagPair@@UEAA@XZ
    virtual ~XmlTagPair();
};

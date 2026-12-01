#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 10 member(s).
class XmlParserState {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?abandonCur@XmlParserState@@QEAAXXZ
    void abandonCur();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getMode@XmlParserState@@QEAA?AW4_XML_MODE@@XZ
    int getMode();
    // Category: Method | Source: PDB Internal
    // Symbol: ?popMode@XmlParserState@@QEAAXXZ
    void popMode();
    // Category: Method | Source: PDB Internal
    // Symbol: ?pushMode@XmlParserState@@QEAAHW4_XML_MODE@@PEAVXmlNode@@@Z
    int pushMode(int, XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?reportError@XmlParserState@@QEAAXPEBG@Z
    void reportError(unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?setCur@XmlParserState@@QEAAXPEAVXmlNode@@@Z
    void setCur(XmlNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?setMode@XmlParserState@@QEAAXW4_XML_MODE@@@Z
    void setMode(int);
protected:
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlParserState@@MEAA@XZ
    virtual ~XmlParserState();
};

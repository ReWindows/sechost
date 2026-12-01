#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 8 member(s).
class XmlInputBuffer {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?construct@XmlInputBuffer@@SAPEAV1@XZ
    static XmlInputBuffer * construct();
    // Category: Method | Source: PDB Internal
    // Symbol: ?eat@XmlInputBuffer@@QEAAXK@Z
    void eat(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?eatString@XmlInputBuffer@@QEAAPEAGXZ
    unsigned short * eatString();
    // Category: Method | Source: PDB Internal
    // Symbol: ?eatWhitespace@XmlInputBuffer@@QEAAXXZ
    void eatWhitespace();
    // Category: Method | Source: PDB Internal
    // Symbol: ?postBuffer@XmlInputBuffer@@QEAAHPEBGK@Z
    int postBuffer(unsigned short const *, unsigned long);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1XmlInputBuffer@@UEAA@XZ
    virtual ~XmlInputBuffer();
};

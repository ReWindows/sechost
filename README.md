# sechost

What `sechost` looks like in every Windows build since Windows 10: its classes,
functions, types and vtables, recovered by [Windissect](https://github.com/razecrs/windissect).

47 distinct binaries so far. Each is one commit, tagged `bin-<key>`.
`windows.json` lists every Windows build and the binary it shipped.

Commits follow build numbers, not release dates. Windows 10 kept getting updates after
Windows 11 began, so a 2025 Windows 10 binary can sit before a 2021 Windows 11 one, and
neighbouring commits can be different Windows versions: compare two specific binaries
rather than reading a big diff between neighbours as one update.

Unofficial: not affiliated with or endorsed by Microsoft. This is analysis output only;
no Microsoft binaries or PDBs are stored here.

## Read it

- `headers/`: recovered C++ class headers.
- `rust/`: generated Rust bindings.
- `structure/`: everything Windissect knows, without addresses, one record per line.
  This is the part to diff.
- `layout/`: the addresses, by record.

## Compare two binaries

```sh
git diff bin-<old key> bin-<new key> -- structure headers
```

The full IR of each binary, with the evidence behind every claim, is attached to the
release of the same name. Without it, rebuild everything but the evidence from the repo:

```sh
windissect rewindows join . --without-build --out ir.json
windissect diff old.json ir.json --markdown-out changes.md
```

Binaries and PDBs come from Microsoft's symbol server, found through
[Winbindex](https://winbindex.m417z.com) by m417z.

## Binaries

| binary | first shipped in | analysis |
| --- | --- | ---: |
| `1436498088-B910F372176A48B4897119A747BCDEEC-1` | Windows 10.0.10240.0 | 3 |
| `1594192388-5B22B626F99D405DBB2DD45D40A43039-1` | Windows 10.0.10240.18638 | 3 |
| `1638587107-D919EBE9BDC542A9961FBADAF9E2F96F-1` | Windows 10.0.10240.19145 | 3 |
| `1641360036-C6ACB0A0D4F345519614FA8B33E071C9-1` | Windows 10.0.10240.19177 | 3 |
| `1646197229-4ED6C198B3EC443EACE99034BD39AFD4-1` | Windows 10.0.10240.19235 | 3 |
| `1680158064-25CDABB828BD4787BE58E4ACB016D34D-1` | Windows 10.0.10240.19869 | 3 |
| `1702963246-3FF682D7959E4D6DBB45FCBFFB3DEB85-1` | Windows 10.0.10240.20402 | 3 |
| `1707975462-578416EBC09C4B63A5DCE41C10F0D103-1` | Windows 10.0.10240.20526 | 3 |
| `1717731002-625D853824F9440DB3DF153B6062E533-1` | Windows 10.0.10240.20680 | 3 |
| `1726720479-16C58962D5C84663BA01C0570A6CB6B0-1` | Windows 10.0.10240.20796 | 3 |
| `1446172338-B7357F1799A54F23875BE43685C746D6-1` | Windows 10.0.10586.0 | 3 |
| `1519887519-1310EBFD569349B187EF7A85C7E17053-1` | Windows 10.0.10586.1478 | 3 |
| `1468635772-30CA1E056912444989DB781BE1F7AE5C-1` | Windows 10.0.14393.0 | 3 |
| `1502169253-0FE5CDF5DE2447A29E0EF8FA0264C062-1` | Windows 10.0.14393.1613 | 3 |
| `1535661298-3EE0CC142F5246A2A0879E93A04D8834-1` | Windows 10.0.14393.2515 | 3 |
| `1594191062-9FCB81A0C74C4186AB39E505B7CEDB07-1` | Windows 10.0.14393.3808 | 3 |
| `1638502164-2761AAB98FD8451A886090FD9A6BF201-1` | Windows 10.0.14393.4825 | 3 |
| `1641358223-BA7902738D274B2F9C0C8D335A69F548-1` | Windows 10.0.14393.4886 | 3 |
| `1646195612-F78401B62F914F38AEF989B6261E214B-1` | Windows 10.0.14393.5006 | 3 |
| `1680161778-108DB7C112C54B2499C71D4D7BA6E681-1` | Windows 10.0.14393.5850 | 3 |
| `1691002410-C3CCA8A4990D4599BA34B3931D3C5470-1` | Windows 10.0.14393.6167 | 3 |
| `1702958580-5E83A8E239A5486098351E8FF97D663B-1` | Windows 10.0.14393.6614 | 3 |
| `1705982638-E101297BF43A4A0CA0204C28B3E7376D-1` | Windows 10.0.14393.6709 | 3 |
| `1709008375-5564B06A58594C948942D893A70F7722-1` | Windows 10.0.14393.6796 | 3 |
| `1717726023-C795C2033BDD41D398C2FC8041DEC657-1` | Windows 10.0.14393.7070 | 3 |
| `1727398452-C90F0F8158E84FCB9FFD16A1B6C74E11-1` | Windows 10.0.14393.7428 | 3 |
| `1742007065-4775972A1ED549C48DD25F6420DD0A18-1` | Windows 10.0.14393.7969 | 3 |
| `1744062416-30B24AC450C449AB977321AB1BF48EC2-1` | Windows 10.0.14393.7973 | 3 |
| `1747709576-7722BD2AAF154A0FA00143C9FC395680-1` | Windows 10.0.14393.8148 | 3 |
| `1767837220-C6D2A41FAB524C4FB5D3884C06135D6B-1` | Windows 10.0.14393.8783 | 3 |
| `1776015349-3837667DD42A43B687DBD936626E4305-1` | Windows 10.0.14393.9060 | 3 |
| `1783743122-2F17641ECCC34B4B9176FA6528C358CD-1` | Windows 10.0.14393.9339 | 3 |
| `1786205594-2854773A232943329216BC7BD5100F23-1` | Windows 10.0.14393.9418 | 3 |
| `1788319692-62584346F8644C62A66BDDA1F1538390-1` | Windows 10.0.14393.9514 | 3 |
| `1791547433-8AB8C0849EE04A2DABA0AEDFAAF91692-1` | Windows 10.0.14393.9612 | 3 |
| `1793866081-3BEE8231820D42C4877D40D25E92D03E-1` | Windows 10.0.14393.9688 | 3 |
| `3032552194-E7E0DA0B718EECFB3E69DF1FFF7A6394-1` | Windows 10.0.15063.0 | 3 |
| `2993526243-7F10513CF7343AF5310F4ACBC7033293-1` | Windows 10.0.15063.1358 | 3 |
| `1500793722-B697F27EF8E4880D5AE2F9A4DFF8E5A6-1` | Windows 10.0.15063.2439 | 3 |
| `3405335299-700DA42901404E2F8A39D001481B8A97-1` | Windows 10.0.16299.0 | 3 |
| `1140614923-18C676EFA8AE59F119628505EA5A1582-1` | Windows 10.0.16299.699 | 3 |
| `4029721844-145BA27E55371F01138B250FCCF402BC-1` | Windows 10.0.16299.1992 | 3 |
| `2857070735-FB62AF008F37EA34DE688BA2DAD33302-1` | Windows 10.0.17134.0 | 3 |
| `3390543054-DD59C601DC7724C916F011C5053A3C9B-1` | Windows 10.0.17134.320 | 3 |
| `708219246-1F9732AABA676B8A926C16F3768C1638-1` | Windows 10.0.17134.1610 | 3 |
| `2102990922-8004A028963B70F8EF501FC40B73B494-1` | Windows 10.0.17763.0 | 3 |
| `2070756970-183A4DD93B5974A1E39A5CD437C09AFB-1` | Windows 10.0.17763.1075 | 3 |

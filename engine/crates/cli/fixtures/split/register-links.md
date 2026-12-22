# Pump requirements

This register sits in a folder of a different depth than the documents it splits into, so a relative link kept as written breaks (#2351).

| ID | Title | Summary | Requirement | Verification |
|---|---|---|---|---|
| HW-REQ-0001 | The pump starts on demand | The pump starts as [the sibling](sibling.md) says. | See [part one](sibling.md#part-one) and [the far file](../../other/far.md "Far"). | Read [a \| b](<sibling.md>), ![the picture](pic.png), [the far one][far], [far][], [far] and <a href="sibling.md">the tag</a>. |
| HW-REQ-0002 | Pump [two](sibling.md) stops | The pump stops. | See [the root path](/docs/other/far.md), [the web](https://example.com/a.md), [the web again][web] and <https://example.com/b>. | Type `[code](sibling.md)` and read `docs/registers/deep/`. |

[far]: ../../other/far.md 'Far | file'
[web]: https://example.com/c.md

# AULA F75 hardware protocol

## Local observations

| Link | USB VID:PID | USB bcdDevice | Configuration collection | Reports |
| --- | --- | --- | --- | --- |
| Wired | `258A:010C` | `0x1100` | MI 1, collection 6, usage page `FF00`, usage `0001` | Feature `06`, 520 bytes. Input `06`, 8 bytes |
| Receiver | `3554:FA09` | `0x3001` | MI 1, collection 1, usage page `FF02`, usage `0002` | Input/output `13`, 20 bytes each |

Windows exposed eight wired and seven receiver top-level HID collections. Several wired vendor collections share the same usage. The collection with 6-byte feature report `05` is outside Keyflux's allowlist. USB bcdDevice is a USB descriptor revision. A user-facing firmware version has not been verified.

## Wired brightness write scope

The write engine requires the observed USB collection and report shape, USB revision `0x1100`, the full six-byte standard F75 identity, and active effect 11. The encoder accepts a brightness value from 0 through 9. It changes only settings payload offset 78 within the 128-byte page. The resulting feature report starts with `06 04 00 00 01 00 80 00`, retains the marker at payload offsets 126–127, and is padded to 520 bytes. Read-back requests use `0x84`. [Settings layout and brightness source](https://github.com/Dahuum/aula-studio/blob/main/docs/PROTOCOL.md), [Framing and capture references](https://github.com/releasium/f75-studio/blob/main/docs/protocol/aula-f75.md)

Windows feature requests in this path use overlapped I/O. After a one-second wait, Keyflux requests cancellation and waits for the outstanding operation to complete before touching its buffers or issuing another request. A timeout can occur after the keyboard accepted a write, so recovery checks live state. [Windows overlapped timeout](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-getoverlappedresultex), [Windows I/O cancellation semantics](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex)

Wired read selectors use the eight-byte header `06 cmd target 00 01 00 lengthLo lengthHi` and zero padding. A feature GET follows the read selector. The response must echo the header. The attached board returned identity `03 00 00 00 00 CD`.

| Read | Command | Target | Payload bytes | Marker offset |
| --- | --- | --- | --- | --- |
| Identity | `82` | 1 | 6 | |
| Settings | `84` | 0 | 128 | 126 |
| Palette | `8A` | 0 | 512 | 506 |
| Base layer | `83` | 0 | 512 | 510 |
| FN layer | `83` | 1 | 512 | 510 |
| Per-key colors | `86` | 0 | 378 | |

Marked regions end or contain `5A A5` at the listed payload offset. The receiver settings read starts with `13 44 01 00 00`. The reply has ten indexed packets with a payload length of 14 bytes for the first nine packets and two bytes in the last. Byte 19 is the low byte of the sum of bytes 0 through 18. The assembled settings marker matches the wired marker.

The receiver palette read starts with `13 49 01 00 00`. The tested board returned 35 checksummed, sequential packets with 14 data bytes each. Its 490-byte palette read does not include the wired bank's marker at offset 506. Store the returned bytes as-is. [Comparison with receiver read and write lengths](https://github.com/Klorenn/TeclaAPP/blob/main/docs/protocolo-receptor-escritura.md)

The report descriptor data from `inspect --descriptors` is reconstructed by HIDAPI from Windows metadata. An exact copy of the USB descriptor would require a USB capture. The local reconstructed descriptors are saved in the ignored `backups` directory.

## Research references

- [Aula-Manager protocol notes](https://github.com/free-soldier28/Aula-Manager/blob/main/docs/PROTOCOL.md)
- [aula-f75-linux protocol notes](https://github.com/cloudglides/aula-f75-linux/blob/main/docs/PROTOCOL.md)
- [aula-keybind hardware notes](https://github.com/vndarkblue/aula-keybind/blob/main/docs/PROTOCOL.md)
- [aulactl](https://github.com/Emircyn/aulactl) and [lumen75](https://github.com/whiskey00/lumen75)
- [OpenRGB SinoWealth F75 contribution](https://gitlab.com/CalcProgrammer1/OpenRGB/-/merge_requests/3062)
- [F75 Studio comparison with OEM traffic](https://github.com/releasium/f75-studio/blob/main/docs/protocol/aula-f75.md)
- [Aula Studio wired bank validation](https://github.com/Dahuum/aula-studio/blob/main/docs/PROTOCOL.md)

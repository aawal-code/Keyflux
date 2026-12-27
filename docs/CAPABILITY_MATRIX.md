# Capability matrix

| Scope | Capability | Evidence | Availability |
| --- | --- | --- | --- |
| Wired USB | Discover configuration collection and standard model identity | Hardware verified | Device and CLI |
| Wired USB | Read settings, palette, base, FN and per-key color banks | Hardware verified | Device and CLI |
| 2.4 GHz | Discover receiver and read settings from linked keyboard | Hardware verified | Device and CLI |
| 2.4 GHz | Read the 490-byte palette from the linked keyboard | Hardware verified | Device and CLI backup |
| 2.4 GHz | Read keymaps and per-key colors | Documented, unverified locally | Pending |
| Wired USB | Store effect 11 brightness with backup and read-back, USB revision `0x1100` | Hardware verified with 9 → 8 → 9 restoration | CLI |
| Wired USB | Store other lighting settings, per-key colors and key maps | Documented, unverified locally | Pending |
| Wired USB | Stream volatile RGB frames using `06/08` | Documented, unverified locally | Pending |
| 2.4 GHz | Stream volatile RGB frames | Experimental, reports disagree on framing and throughput | Pending |
| 2.4 GHz | Change persistent configuration | Documented, unverified locally | Disabled |
| Knob | Ordinary Windows consumer controls | Consumer collection enumerated, gestures unverified locally | Hardware behavior only |
| Knob | Remapped gestures and suppression of original volume reports | Experimental | Pending |
| Windows | Save local wired and receiver snapshots, switch desktop theme | Host-level | Device and CLI for backups |
| Windows | Audio analysis, contextual automation, profiles and macros | Host-level | Pending |
| Hardware | Firmware updates, factory reset, Bluetooth configuration | Unsupported by this build | Unavailable |
| Hardware | Battery percentage, polling, debounce and sleep control | Requires local verification | Pending |

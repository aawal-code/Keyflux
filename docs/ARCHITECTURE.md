# Architecture

`discovery` enumerates target IDs through HIDAPI and uses Windows HID preparsed data to identify report lengths and IDs. Paths stay inside the process. `protocol` defines typed wired read selectors and response validation. `receiver` assembles the receiver's checksummed configuration fragments. `device` resolves an unambiguous collection and exposes the validated configuration read and backup workflow shared by the CLI and desktop.

The Slint window owns presentation state. The desktop sends one job at a time to a dedicated worker and receives results on the UI event loop. The worker waits on a channel between commands. It joins when the window exits. Updates currently happen on initial discovery and explicit refresh. Per-user file locks enforce one desktop instance and one active device query across the CLI and desktop.

The wired version 1 snapshot retains the original five-bank JSON shape. The receiver snapshot records the transport, receiver USB revision, and the exact settings and palette payloads returned. Both writers flush a temporary sibling file before publishing it at a new path without overwriting an existing backup.

The persistent hardware engine holds the per-user lease through identity checks, full backup, current settings check, write, read-back, and any restoration. Its encoder can produce a settings report only for a one-byte change to the active effect's brightness. An uncertain failure is reconciled with current settings before Keyflux considers one compensating write. The receiver module has no persistent write operation.

Keep later input capture, Windows actions, audio analysis, and frame rendering separate from the HID transport. Route device commands through one writer. A lighting frame stream may coalesce obsolete frames. Configuration transactions need ordered execution and a fresh backup.

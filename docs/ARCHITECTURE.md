# Architecture

`discovery` enumerates target IDs through HIDAPI and uses Windows HID preparsed data to identify report lengths and IDs. Paths stay inside the process. `protocol` defines typed wired read selectors and response validation. `receiver` assembles the receiver's checksummed configuration fragments. `device` resolves an unambiguous collection and exposes the validated configuration read and backup workflow shared by the CLI and desktop.

The Slint window owns presentation state. The desktop sends one job at a time to a dedicated worker and receives results on the UI event loop. The worker waits on a channel between commands. It joins when the window exits. Updates currently happen on initial discovery and explicit refresh. Per-user file locks enforce one desktop instance and one active device query across the CLI and desktop.

Keep later input capture, Windows actions, audio analysis, and frame rendering separate from the HID transport. Route device commands through one writer. A lighting frame stream may coalesce obsolete frames. Configuration transactions need ordered execution and a fresh backup.

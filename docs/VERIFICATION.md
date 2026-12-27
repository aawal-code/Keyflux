# Verification

## Physical hardware

- Windows enumerated wired `258A:010C` and receiver `3554:FA09`, 15 top-level collections total. HIDAPI reconstructed a descriptor for every collection.
- The wired query returned the expected standard model identity. The five bank reads succeeded and a 2,042-byte aggregate configuration snapshot was saved to the ignored backup directory.
- With the board switched to 2.4 GHz, the receiver returned all ten settings fragments. The 128-byte result passed checksum, sequence and marker validation.
- In the desktop Device window, the receiver read button returned the same 128-byte settings page and displayed effect 11. The wired backup control was disabled while the wired interface was absent.
- No persistent operations were executed.

## Phase 1

- The physical receiver returned a 128-byte settings page and a 490-byte palette. All 45 reply fragments passed checksum, sequence and length validation. The receiver palette matched the first 490 bytes of the original wired palette. The receiver backup stores both banks as received.
- The renamed Device window saved a receiver backup with both banks under the local Keyflux data directory. The CLI saved a separate backup in the ignored workspace backup directory.
- In wired mode, the Device window and CLI each saved a fresh five-bank snapshot. All five banks matched the original snapshot byte-for-byte. The original backup file's SHA-256 was unchanged.
- Backup serialization tests verify that an existing file survives a second save attempt and that the temporary file is cleaned up.
- After owner approval, the physical standard F75 reported USB revision `0x1100`, model identity `03 00 00 00 00 CD`, and effect 11 at brightness 9. The hardware engine wrote 8, verified the settings page, restored 9, and verified all five banks. An independent CLI read produced a snapshot identical to the fresh pre-write backup. The original Phase 0 backup was unchanged.
- Simulated transactions cover invalid and stale requests, timeout before and after device acceptance, interrupted transfers, and disconnection after submission. A Windows file-lock test verifies that a second handle cannot acquire the same lease. The physical test used a stable USB connection.

## Automated

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. Wired protocol unit tests use synthetic report fixtures and a simulated exchange. The receiver parser tests use synthetic checksummed fragments and deliberately corrupt them to test rejection.

## Installer

`installer/smoke-test.ps1 -ProbeReceiver` installed the x64 diagnostics build per user, checked registration and installed files, read the connected keyboard through the installed CLI, and removed the install. The release app uses a statically linked MSVC runtime. The installer is unsigned. A clean-machine test remains pending.

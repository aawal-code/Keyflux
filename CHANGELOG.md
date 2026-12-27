# Changelog

## Unreleased

- Added receiver backups containing the settings and the 490-byte palette returned by the tested F75.
- Wired and receiver backups now publish a fully written JSON file and refuse to replace an existing backup.
- Verified a wired effect 11 brightness change from 9 to 8 and restoration to 9 on the physical F75. All five banks matched the pre-write backup after restoration.
- Added a serialized settings write engine with backup, exact read-back, and bounded recovery.

## 0.1.0

- Adopted the Keyflux name and added MIT licensing, contributor documentation, and Windows CI.
- Inspected the physical AULA F75 and 2.4 GHz receiver on Windows x64.
- Added wired model identification, validation of five wired configuration banks and JSON backups.
- Added checksum-validated wireless settings reads.
- Added a native Device window and per-user diagnostics packaging.

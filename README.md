# Keystone

Keystone is an offline Windows utility for the standard tri-mode AULA F75. This development build provides read-only Device diagnostics and USB configuration backups. The full control center is in development.

## Device diagnostics

Open Keystone, select **Refresh devices** after changing connection mode, then select **Read configuration** beside the active connection. Receiver presence only confirms the USB dongle is plugged in. A successful settings read confirms that the keyboard responded. **Save wired backup** writes a copy of the five readable banks to `%LOCALAPPDATA%\Keystone\Backups`.

## Build and run

Use the Rust x64 MSVC toolchain with Visual Studio Build Tools and the Windows SDK.

```powershell
cargo run --locked --bin keystone-desktop
cargo run --locked -- inspect --descriptors
cargo run --locked -- probe-wired
cargo run --locked -- probe-receiver
cargo run --locked -- backup-wired f75-original.json
```

The diagnostics binary can show descriptor bytes reconstructed from Windows HID preparsed data. Backups contain device configuration and key assignments. Keep them private.

Build the per-user x64 diagnostics installer with `installer/build.ps1` and Inno Setup 6.7.3. The installer and both executables run offline.

See [hardware evidence](docs/HARDWARE_PROTOCOL.md), [capabilities](docs/CAPABILITY_MATRIX.md), [verification](docs/VERIFICATION.md) and [third-party notices](docs/THIRD_PARTY_NOTICES.md).

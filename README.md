# Keyflux

Keyflux is a lightweight, native Rust control center for the standard tri-mode AULA F75 on Windows 11 x64. It runs offline.

## Current status

Phase 0 verified read-only communication with the physical keyboard over wired USB and its 2.4 GHz receiver. Wired diagnostics identify the model and read all five configuration banks. Receiver diagnostics read the settings page from the linked keyboard. The unsigned development installer passed per-user install and uninstall checks on the development machine.

Advanced key remapping, programmable rotary controls, per-key RGB, real-time audio visualization, and automation are on the [development roadmap](docs/DEVELOPMENT_PLAN.md). See the [capability matrix](docs/CAPABILITY_MATRIX.md) for the precise support level for each feature.

## Device diagnostics

Open Keyflux, select **Refresh devices** after changing connection mode, then select **Read configuration** beside the active connection. Receiver presence only confirms the USB dongle is plugged in. A successful settings read confirms that the keyboard responded. **Save wired backup** writes a copy of the five readable banks to `%LOCALAPPDATA%\Keyflux\Backups`.

## Build and run

Use the Rust x64 MSVC toolchain with Visual Studio Build Tools and the Windows SDK.

```powershell
cargo run --locked --bin keyflux-desktop
cargo run --locked -- inspect --descriptors
cargo run --locked -- probe-wired
cargo run --locked -- probe-receiver
New-Item -ItemType Directory -Path backups -Force
cargo run --locked -- backup-wired backups/f75-original.json
```

The diagnostics binary can show descriptor bytes reconstructed from Windows HID preparsed data. Backups contain device configuration and key assignments. Keep them private.

Build the per-user x64 diagnostics installer with `installer/build.ps1` and Inno Setup 6.7.3. The installer and both executables run offline.

See [hardware evidence](docs/HARDWARE_PROTOCOL.md), [verification](docs/VERIFICATION.md), and [contributing](CONTRIBUTING.md).

## License

Keyflux is [MIT licensed](LICENSE). Dependencies and bundled materials retain their [respective licenses](docs/THIRD_PARTY_NOTICES.md).

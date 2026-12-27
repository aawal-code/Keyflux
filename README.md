<div align="center">

# Keyflux

**Your keyboard. Your rules.**

A native Rust control center for the AULA F75.

![Rust](https://img.shields.io/badge/Rust-native-171717?style=flat-square&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-11%20x64-171717?style=flat-square)
![Hardware](https://img.shields.io/badge/AULA-F75-171717?style=flat-square)
![Status](https://img.shields.io/badge/Status-Early%20development-C89B54?style=flat-square)

[Overview](#overview) · [Capabilities](#capabilities) · [Compatibility](#compatibility) · [Roadmap](#roadmap) · [Contribute](#contributing)

</div>

---

## Overview

Keyflux is an independent, open-source project building a lightweight alternative to the official AULA F75 configuration software.

The objective is to make the keyboard genuinely programmable: remap keys, customize the rotary encoder, design lighting effects, visualize system audio, build macros and switch profiles without a heavy desktop runtime.

Keyflux is hardware-first. Native functionality should remain native; features beyond the keyboard's firmware will be implemented through an optional Windows background runtime.

No account. No cloud dependency. No telemetry by design.

> [!IMPORTANT]
> **Keyflux is in early development.** The Windows diagnostics app reads wired and receiver configuration. The first verified persistent operation adjusts brightness for wired effect 11 on the detected standard F75 revision.

## What works today

The initial diagnostic implementation has been tested against a physical standard AULA F75.

| Capability | Status |
| :--- | :--- |
| Wired USB device identification | Hardware-verified |
| Wired reading of all five configuration banks | Hardware-verified |
| Original configuration backup | Verified |
| 2.4 GHz configuration settings read | Hardware-verified |
| 2.4 GHz settings and palette backup | Hardware-verified |
| Wired brightness change and restoration | Hardware-verified for effect 11 and USB revision `0x1100` |
| Windows x64 desktop diagnostics and CLI | Implemented |
| Per-user installation and uninstallation | Verified |
| Formatting, Clippy and automated tests | See [verification notes](docs/VERIFICATION.md) |

The Phase 0 verification did not change the keyboard's configuration.
See [verification notes](docs/VERIFICATION.md) for the physical hardware and automated checks.

## Capabilities

The following is the intended product scope. Features marked **Planned** are not claims of current functionality.

| Module | Intended capabilities | Status |
| :--- | :--- | :--- |
| Keyboard | Per-key remapping, base and FN layers, shortcuts, key locks and input testing | Planned |
| Rotary encoder | Contextual knob actions, scrolling, zoom, per-app volume, shortcuts and automation | Planned |
| Lighting | Firmware effects, per-key RGB, zones, palettes and live animations | Partial: wired brightness for effect 11 |
| Audio | Real-time system audio analysis and music-reactive lighting | Planned |
| Macros | Keyboard and mouse sequences, delays, repeats and cancellation | Planned |
| Profiles | Manual and application-aware settings, mappings and lighting | Planned |
| Device | Battery and supported hardware settings, backup and recovery | Partial: read-only diagnostics |
| Runtime | System tray, optional startup, reconnect and background actions | Planned |

### Make every turn count

The rotary encoder should be more than a volume control. Keyflux aims to give it application-specific actions:

- **Desktop:** master or per-application volume.
- **Browser:** scroll, switch tabs or zoom.
- **Creative tools:** change brush size or scrub a timeline.
- **Developer tools:** navigate tabs and workspaces.
- **Custom:** trigger shortcuts, profiles or macros.

Available gestures will depend on what the F75 firmware exposes. Host-side actions must avoid duplicate events and must not intercept unrelated devices.

### See what you hear

Keyflux plans to capture system playback audio through Windows WASAPI Loopback and map its characteristics to the keyboard's LEDs in real time.

Target visualizers include:

- Spectrum analyzer and stereo VU meters
- Bass pulse and beat waves
- Frequency zones and audio ripples
- Reactive gradients and custom palettes

Sensitivity, brightness, response, smoothing and refresh rate will be configurable. The audio engine will operate locally without retaining recordings or requiring microphone access.

### Design principles

- Native Rust application, not an Electron wrapper.
- A restrained, accessible interface with dark and light themes.
- Event-driven device communication and efficient background processing.
- Explicit distinctions between onboard settings and PC-powered actions.
- Backup-first configuration, capability detection and recoverable errors.
- Real hardware verification instead of simulated feature claims.

## Compatibility

| Device / connection | Support |
| :--- | :--- |
| AULA F75 — Windows 11 x64 | Primary target |
| Wired USB | Read-only diagnostics verified |
| 2.4 GHz wireless receiver | Settings and palette reads verified |
| Bluetooth | Not a primary target; configuration unverified |
| F75 Pro, F75 Max and other AULA models | Not verified |
| Other operating systems | Not currently targeted |

Hardware revisions can expose different interfaces, commands and capabilities. Detection is not proof of complete compatibility.

## Installation

There is no public stable release yet.

When public builds become available, they will be distributed through the [GitHub Releases](https://github.com/aawal-code/Keyflux/releases) page.

Early diagnostic installers may be unsigned. Review the release notes and source provenance before running a build. See [hardware safety](docs/HARDWARE_SAFETY.md) for the write allowlist and recovery steps.

### Build from source

Install stable Rust for Windows x64 MSVC and Visual Studio Build Tools with the Windows SDK.

```powershell
cargo run --locked --bin keyflux-desktop
cargo run --locked -- inspect --descriptors
cargo run --locked -- probe-wired
cargo run --locked -- probe-receiver
New-Item -ItemType Directory -Path backups -Force
cargo run --locked -- backup-wired backups/f75-original.json
cargo run --locked -- backup-receiver backups/f75-receiver.json
```

To build the per-user diagnostics installer, run `installer/build.ps1` with Inno Setup 6.7.3. The desktop backup action saves a local copy under `%LOCALAPPDATA%\Keyflux\Backups`.

## Architecture

Keyflux separates hardware transport and protocol handling from device state, application UI and host automation.

```text
Desktop UI
    |
Application core
    |
    +-- Device discovery & HID protocol
    |       +-- Wired USB
    |       +-- 2.4 GHz receiver
    |
    +-- Key mapping & rotary actions
    +-- Lighting renderer
    |       +-- System audio analysis
    |
    +-- Macro & profile engine
    +-- Windows background runtime
```

This diagram represents the target architecture, not a claim that every module has been implemented.

Protocol research draws on public interoperability work, including [Aula-Manager](https://github.com/free-soldier28/Aula-Manager), [aula-keybind](https://github.com/vndarkblue/aula-keybind) and [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB). Third-party code and protocol references must retain their applicable attribution and licensing.

## Roadmap

- [x] **Phase 0** — Hardware research, device identification, read-only diagnostics and backups
- [x] **Phase 1** — Validated configuration reads and backups, reversible wired brightness writes
- [ ] **Phase 2** — Native desktop interface and design system
- [ ] **Phase 3** — Keyboard remapping and supported FN layers
- [ ] **Phase 4** — RGB control and live animation engine
- [ ] **Phase 5** — System audio analysis and music visualizers
- [ ] **Phase 6** — Programmable rotary encoder and Windows actions
- [ ] **Phase 7** — Macros, profiles and contextual automation
- [ ] **Phase 8** — Background runtime, reconnect and device management
- [ ] **Phase 9** — UI refinement, performance measurements and regression testing
- [ ] **Phase 10** — Release-ready Windows installer and documentation

Progress is tracked by verified implementation, not by interface mockups.

## Hardware safety

Keyflux communicates with a physical device. Configuration commands can have persistent consequences.

- Read and preserve the original configuration before persistent changes.
- Validate hardware identities and command compatibility.
- Keep live RGB streaming separate from nonvolatile configuration writes.
- Verify configuration changes through read-back where supported.
- Do not perform arbitrary undocumented writes or automatic firmware flashing.
- Do not enable persistent 2.4 GHz writes until validated for reliability and recovery.

Close competing keyboard configuration utilities before communicating with the device. Never publish private configuration backups or unredacted diagnostic captures in public issues.

## Contributing

Contributions are welcome, especially in these areas:

- Hardware protocol documentation and sanitized captures
- F75 firmware revision and connection testing
- Rust development and Windows integrations
- Keyboard LED mapping and visualizations
- Accessibility, UX and performance testing

Open a [GitHub issue](https://github.com/aawal-code/Keyflux/issues) to report problems or discuss significant changes.

For hardware reports, include the keyboard model, connection mode, firmware version if available, application version and reproducible steps. Remove personal or sensitive data before attaching logs.
See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Keyflux is licensed under the [MIT License](LICENSE). Third-party components retain their own licenses. See [third-party notices](docs/THIRD_PARTY_NOTICES.md).

## Disclaimer

Keyflux is an independent, unofficial project. It is not affiliated with, endorsed by, or supported by AULA or its hardware partners. Product and company names belong to their respective owners.

Use experimental hardware functionality with care.

---

<div align="center">

**Keyflux** · Built for control, not compromise.

[Report a problem](https://github.com/aawal-code/Keyflux/issues) · [Explore releases](https://github.com/aawal-code/Keyflux/releases)

</div>

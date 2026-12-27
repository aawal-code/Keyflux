# Contributing to Keyflux

Keyflux targets Windows 11 x64 and the standard tri-mode AULA F75. Install stable Rust for the MSVC target and Visual Studio Build Tools with the Windows SDK.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --bin keyflux-desktop
```

Keep changes focused. Include reproduction steps, connection type, and the checks you ran in your pull request. Update [verification notes](docs/VERIFICATION.md) and the [capability matrix](docs/CAPABILITY_MATRIX.md) when the hardware evidence changes. Describe fixture and mock results separately from physical tests.

Read [hardware safety](docs/HARDWARE_SAFETY.md) before touching the protocol. Place local configuration snapshots in `backups/`. Remove serial identifiers, personal paths, and user input before sharing diagnostic output. For vulnerabilities, follow [the security policy](SECURITY.md).

Keyflux contributions are distributed under [MIT](LICENSE). Include provenance and applicable notices whenever introducing third-party code or assets.

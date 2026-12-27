# Keyflux engineering instructions

- Build and test on Windows x64. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` before committing.
- Record the exact evidence for each hardware capability in [the capability matrix](docs/CAPABILITY_MATRIX.md). Treat community reports, simulated tests and local hardware outcomes as distinct evidence.
- Verify HID collection and model identity before introducing a writable operation. Keep wired and wireless protocol encoders independent and restrict hardware traffic to explicitly supported commands.
- Follow [hardware safety](docs/HARDWARE_SAFETY.md). Keep personal backups, device paths, and captures out of Git.
- Use incremental commits. The public upstream is `https://github.com/aawal-code/Keyflux`. Review Git history and ignored paths before publishing.

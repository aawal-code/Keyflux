# Third-party notices

Keyflux's protocol code was written from published interface behavior. The references and their provenance are listed in [the hardware protocol notes](HARDWARE_PROTOCOL.md).

Keyflux's own code is [MIT](../LICENSE). The desktop uses Slint under its Royalty-Free License 2.0, with attribution in **About**. This is a separate license for Slint. The Rust `hidapi` crate uses MIT and this build selects its Windows-native Rust backend. Runtime dependency license files are included with the installer. [Slint license](https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md), [Rust hidapi](https://github.com/ruabmbua/hidapi-rs)

The installer is built using Inno Setup. Use a compiler license appropriate to your distribution. [Inno Setup license](https://jrsoftware.org/files/is/license.txt)

The Cargo archives for the following dependencies omit their upstream license files. The packaging script adds the corresponding license text from the upstream repositories.

- `clipboard-win`, Boost Software License 1.0. [Upstream license](https://github.com/DoumanAsh/clipboard-win/blob/f5c82a7986ab40b61fc11969cdc10a243e73c175/LICENSE)
- `lyon_algorithms`, `lyon_extra`, `lyon_geom`, and `lyon_path`, MIT option. [Upstream license](https://github.com/nical/lyon/blob/db98d26a1a90076a7a894262dcb51117eef643c8/LICENSE-MIT)
- `rspolib`, MIT. [Upstream license](https://github.com/mondeja/rspolib/blob/8170d99ebad29d894712ccb3dc6d0be2198d3055/LICENSE)
- `taffy`, MIT. [Upstream license](https://github.com/DioxusLabs/taffy/blob/0064bd54cbe38bf1d8bcd6ec6ab0704d45fb048a/LICENSE)

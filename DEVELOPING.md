# Building AccessDood

You need Rust with the 64-bit Windows MSVC toolchain. `cargo build --release` builds the two mod files, and `cargo test` runs the tests. Some tests read an installed copy of the game. If yours isn't in Steam's usual folder, set `DISGAEA5_DIR` to the game folder.

`scripts/Package-Release.ps1` makes the release downloads. It also needs PowerShell 7, the .NET SDK and the [Prism 1.0.0-rc1](https://github.com/ethindp/prism/releases/tag/v1.0.0-rc1) release for Linux x64, which includes `prism.dll`.

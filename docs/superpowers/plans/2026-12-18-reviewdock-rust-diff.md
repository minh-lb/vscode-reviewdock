# ReviewDock Rust diff implementation plan

**Goal:** Move the provider-independent diff engine to Rust without changing ReviewDock's VS Code identity, supported review providers, or installation.

**Boundaries:** Keep activation, SecretStorage, network adapters and React rendering in TypeScript. Move unified patch parsing, verified full-file context and provider anchor mapping into a single Rust-to-Wasm core. Use the same module in both the Node extension host and the Chromium webview. Build it into the VSIX; never fetch Wasm at runtime and don't require Rust on the user's machine.

- [ ] Port the four existing operations against repo fixtures; preserve the exact rows and conservative comment anchors. Run Rust unit and integration checks.
- [ ] Route existing TS entry points to the compiled module with JSON input/output; don't ship a second parser. Allow Wasm compilation in the nonce-protected webview without opening eval or network access.
- [ ] Bundle and test in CI. Keep one VSIX for Linux, macOS and Windows. Validate app activation, JS parity tests and archive contents. Do not publish or tag as part of this migration.

Native GUI and provider API endpoints remain outside the Rust boundary. A Rust rewrite of the VS Code extension host or React webview would change the product rather than port the engine.

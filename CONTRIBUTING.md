# Contributing

This repository powers `@iwasraisedonedm`’s GitHub profile. Small fixes to the Rust dashboard, SVG output, accessibility, and documentation are welcome. Use [Issues](https://github.com/iwasraisedonedm/iwasraisedonedm/issues) to discuss larger changes before starting.

See [Development](DEVELOPMENT.md) for the module layout, local preview, and Worker setup. Before opening a pull request, run `cargo fmt --all -- --check`, `cargo test`, and `cargo check --target wasm32-unknown-unknown`. For a rendering change, run `cargo run --bin preview` and compare the desktop and mobile output. For Worker changes, use `npm ci` and `npm run deploy -- --dry-run` to verify packaging without deploying.

`profile.json` is refreshed by automation and must contain public data only. Do not include tokens or other secrets in fixtures, screenshots, or logs. Preserve third-party notices, including the [font license](assets/JetBrainsMono-OFL.txt).

See [Support](SUPPORT.md) for help and [Security](SECURITY.md) for reporting vulnerabilities privately.

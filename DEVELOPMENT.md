# Development

## Run locally

```sh
cargo test
cargo run --bin preview
npm install
npm run dev
```

The Rust preview is written to `preview/profile.svg`. The Worker serves the dynamic version at `/tui.svg` and reads public GitHub account and repository details. SVG output embeds the Tiny5 font under its SIL Open Font License, so GitHub viewers get the same small pixel-style lettering without a system font dependency.

## Add a module

Add a Rust module under `src/modules/` and implement `ProfileModule` with a stable ID, title, and `render` method. Register it in `src/modules/mod.rs` and update the dashboard layout in `src/ui.rs` if it needs a new panel area.

For remote data, add an adapter in `src/worker.rs`, map its response into `ProfileData`, and use the existing Worker Cache API helper pattern in `get_json`. Keep panel rendering independent from network calls so the local preview can use `profile.json`.

## Deploy

After confirming the Cloudflare account and authenticating Wrangler, run:

```sh
npm run deploy
```

Then replace `YOUR_WORKER_SUBDOMAIN` in the profile README image URL with the deployed Worker host.

# Development

## Run locally

```sh
cargo test
cargo run --bin preview
npm install
npm run dev
```

The Rust preview writes desktop and mobile SVGs under `preview/`. The Worker serves a wide version at `/tui.svg` and a stacked, larger-type version at `/tui.svg?layout=mobile`. A scheduled GitHub Action refreshes `profile.json` twice daily using GitHub's authenticated API and the repository's built-in token. The Worker reads that public snapshot and caches it for five minutes, while browsers and CDNs cache the rendered SVG for five minutes with a short stale window. If the snapshot cannot be fetched, it renders the built-in fallback. Both SVGs embed a subsetted JetBrains Mono font under the SIL Open Font License.

## Add a module

Add a Rust module under `src/modules/` and implement `ProfileModule` with a stable ID, title, and `render` method. Register it in `src/modules/mod.rs` and update the dashboard layout in `src/ui.rs` if it needs a new panel area.

For remote data, add an adapter in `src/worker.rs`, map its response into `ProfileData`, and use the existing Worker Cache API helper pattern in `get_json`. For GitHub profile stats, update the scheduled refresh workflow and keep the Worker on the cached public snapshot. Keep panel rendering independent from network calls so the local preview can use `profile.json`.

## Deploy

After confirming the Cloudflare account and authenticating Wrangler, run:

```sh
npm run deploy
```

The profile README uses `<picture>` to select the stacked layout on narrow screens. Cloudflare Access has a public bypass scoped only to the image path; the rest of the account's Workers remain behind the existing account-member policy. Keep the Worker path and Access application destination in sync if either changes.

GitHub Actions runs formatting, unit tests, a Wasm target check, and a Wrangler dry-run on pushes to `main`, pull requests, and manual dispatches. That workflow has read-only repository permissions and does not deploy. A separate scheduled workflow has `contents: write` permission only to refresh `profile.json` on `main`.

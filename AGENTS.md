# AGENTS.md

Rules for AI agents (and humans) working in this repository.

## Architecture

Rust → `wasm32-unknown-unknown` Cloudflare Worker (`worker` 0.9 crate), with:

- `src/core/model.rs` — pure domain types (`ProjectMeta`, `ProjectCategory`, `ProjectSection`, `Block`). No `worker` imports here or anywhere in `src/core` except `mod.rs`'s trait signature and `templates.rs` wrappers, so `cargo test` runs natively.
- `src/core/mod.rs` — the `ShowcaseProject` trait: `meta()` is required; `register_routes()` / `serve()` are optional hooks for modules that expose extra endpoints under `/projects/<slug>/...`.
- `src/core/registry.rs` — aggregation, category filtering, slug lookup. The `enabled` flag is applied in exactly one place; disabled projects are invisible to every surface.
- `src/core/templates.rs` — Askama wrappers (`HomePage`, `ProjectGridTemplate`, `ProjectDetailTemplate`, `NotFoundTemplate`) + template render tests.
- `src/projects/` — one self-contained module per showcase entry.
- `src/lib.rs` — the `#[event(fetch)]` router and JSON/HTML response plumbing.

### Hot-swap: add / update / disable a project (2 steps)

1. Create or edit a module in `src/projects/` implementing `ShowcaseProject`
   (flip `enabled: false` to hide it everywhere without deleting code).
2. Add one line to `all_projects()` in `src/projects/mod.rs`.

Nothing else may need to change: routing, filtering, the JSON API and the templates
all flow from the registry.

## Project skills

Installed under `.opencode/skills/` (sources in `.agents/skills/`):

- `cloudflare-project-setup` — wrangler init/login/config tasks.
- `cloudflare-workers-deploy` — deploy, secrets, `wrangler dev` verification habits.
- `github-actions` — CI pipeline conventions when touching `.github/workflows/`.
- `rust-skills` — Rust idiom rules; consult while writing/reviewing any `.rs` change.
- `frontend-design` — visual direction rules for `templates/` and `public/css/site.css`.

Use them whenever the task they describe comes up; they are project-local and free of
paid dependencies.

## Deployment & CI/CD rules

- `wrangler.toml`: `main = "build/worker/shim.mjs"`, assets from `./public`.
- Never commit secrets. `.dev.vars` and `.wrangler/` are gitignored; keep them that way.
- `.github/workflows/deploy.yml` is the only pipeline: PRs run `cargo test` + wasm clippy;
  pushes to `main` additionally deploy with `cloudflare/wrangler-action@v4` using
  `CLOUDFLARE_API_TOKEN` / `CLOUDFLARE_ACCOUNT_ID` repo secrets.
  See README "Cloudflare Deployment & CI/CD Setup" for token and custom-domain instructions.
- Static assets (CSS/JS/SVG) live in `public/` and are served by the edge assets binding —
  do not inline large assets into Rust strings.

## Mandatory verification after every change

Run all three from the repo root and do not finish until they pass:

```sh
cargo check --target wasm32-unknown-unknown
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
```

For routing/asset changes additionally: `worker-build --release && npx wrangler dev`
and curl `/health`, `/`, `/api/projects`, `/partials/projects?category=netbox`,
`/projects/<slug>` and a 404 case.
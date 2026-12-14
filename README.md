# cloudflare-kalphari

A modular engineering-portfolio & project-showcase site served as a **Rust Worker on
Cloudflare**. Rust on `wasm32-unknown-unknown`, Askama for compile-checked templates,
Askama-free static assets on the edge, and hands-off CI/CD via GitHub Actions.

- Zero JS frameworks. Progressive enhancement only: category filter pills swap a grid
  fragment with `fetch`, and every interaction still works as a plain link without JS.
- Dark/light theme persisted in `localStorage`, styled entirely with CSS custom properties.
- Each showcased project is a self-contained module; adding one is a two-step edit
  (see [AGENTS.md](AGENTS.md)).

## Routes

| Route | Purpose |
| --- | --- |
| `GET /` | Landing page: profile header, category filter bar, project grid |
| `GET /partials/projects?category=<slug>` | Filtered grid fragment (no-reload filtering) |
| `GET /projects/:slug` | Project case study (404 page for unknown/disabled slugs) |
| `GET /api/projects` | JSON metadata for all enabled projects |
| `GET /health` | `{"status":"ok"}` liveness probe |

## Local development

```sh
cargo test                                                    # native unit + template tests
worker-build --release                                        # produces build/worker/shim.mjs
npx wrangler dev --port 8787                                  # http://127.0.0.1:8787
```

## Cloudflare Deployment & CI/CD Setup

The `deploy.yml` GitHub Action builds and deploys on every push to `main`; pull requests
run the same test & clippy gates without deploying. To enable it:

1. **Create a Cloudflare API token** — in the Cloudflare dashboard go to
   *My Profile → API Tokens → Create Token* and use the **Edit Cloudflare Workers**
   template, scoped **only** to the target account (Account → Cloudflare Workers → Edit).
2. **Add repository secrets** — under GitHub *Settings → Secrets and variables → Actions*,
   add:
   - `CLOUDFLARE_API_TOKEN` — the token from step 1.
   - `CLOUDFLARE_ACCOUNT_ID` — your Cloudflare account id (dashboard right sidebar).
3. **First deploy & custom domain** — push to `main` and let the action publish the worker.
   Then attach your Cloudflare-registered domain in the dashboard under the worker's
   **Custom Domains** tab (Workers & Pages → cloudflare-kalphari → Settings → Domains & routes).

## Verification

```sh
cargo check --target wasm32-unknown-unknown
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
```

All three must pass before a change is considered done. See `AGENTS.md` for the rules
agents must follow on every edit.
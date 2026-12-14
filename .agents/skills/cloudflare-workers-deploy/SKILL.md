---
name: cloudflare-workers-deploy
description: |
  Deploy serverless code to Cloudflare Workers or static/SPA web assets to Cloudflare Pages using Wrangler CLI. Use this skill when deploying to Cloudflare, publishing a Worker, setting secrets, running wrangler deploy, or wrangler pages deploy.
---

# Cloudflare Workers & Pages Deployments

This skill guides you through deploying serverless code to Cloudflare Workers, configuring secure secrets, running local tests, and publishing static assets to Cloudflare Pages.

## 1. Environment Secrets

Securely configure production credentials and API keys in Cloudflare's KMS (values are encrypted and never committed):

```bash
wrangler secret put DB_PASSWORD
wrangler secret put AUTH_TOKEN
```

## 2. Serverless Worker Structure

Cloudflare Workers use the standard Web Fetch API format. Below is a production-ready entrypoint `src/index.ts`:

```typescript
export interface Env {
  // Define bindings from wrangler.toml and secrets
  MY_KV: KVNamespace;
  DB_PASSWORD: string;
}

export default {
  async fetch(request: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
    const url = new URL(request.url);
    
    if (url.pathname === "/api/data") {
      // Read data from Cloudflare Key-Value (KV) store
      const cached = await env.MY_KV.get("cached_data");
      return new Response(cached || "No cache found", {
        headers: { "content-type": "application/json" }
      });
    }

    return new Response(`Worker Active. Method: ${request.method}`, {
      status: 200,
      headers: { "content-type": "text/plain" }
    });
  }
};
```

## 3. Local Development

Test your Workers or Pages project locally under a simulated edge environment:

```bash
wrangler dev
```
*This starts a local server on port 8787 with full support for KV/D1 database bindings.*

## 4. Deploying to Cloudflare

### Deploy Cloudflare Workers (Serverless Functions)
Directly compile, bundle, and deploy your Worker script to your Cloudflare subdomain:

```bash
wrangler deploy
```

### Deploy Cloudflare Pages (Static Web / SPA)
Deploy a compiled web directory (like `public/` or `dist/`) directly to Cloudflare Pages:

```bash
wrangler pages deploy public --project-name="my-cool-frontend"
```

## Verification Steps

1. Curl your local worker to verify responses:
   ```bash
   curl http://localhost:8787/
   ```
2. Retrieve active worker deployment statuses:
   ```bash
   wrangler deployments list
   ```

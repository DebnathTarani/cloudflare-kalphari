---
name: cloudflare-project-setup
description: |
  Install and authenticate Wrangler CLI, set up global/project configuration, and link local workspace directory to Cloudflare dashboard. Use this skill when the user mentions initializing Wrangler, wrangler login, configuring wrangler.toml, or authenticated Cloudflare.
---

# Cloudflare Project Setup & Authentication

This skill guides you through installing and authenticating Wrangler (the Cloudflare Developer Platform CLI), structuring a project, and defining environments within `wrangler.toml`.

## Prerequisites

- **Wrangler CLI**: Must be installed globally or as a project devDependency:
  ```bash
  npm install -g wrangler
  ```
- **Cloudflare Account**: Ensure you have an active account on [cloudflare.com](https://dash.cloudflare.com).

## 1. Authentication

Authenticate your local terminal with Cloudflare. This triggers an interactive web authentication flow:

```bash
wrangler login
```

If deploying via a CI/CD pipeline or automated non-interactive terminal, obtain a Cloudflare API Token and set it as an environment variable:

```bash
export CLOUDFLARE_API_TOKEN="your_api_token"
export CLOUDFLARE_ACCOUNT_ID="your_account_id"
```

Verify authentication status by listing account details:

```bash
wrangler whoami
```

## 2. Project Scaffolding

To create a new project directory structure using standard Cloudflare templates:

```bash
npm create cloudflare@latest
```
*Choose a project directory name, select 'Hello World' Worker script, and choose TypeScript or JavaScript.*

## 3. Configure wrangler.toml

A `wrangler.toml` file at the root of your project configures your serverless Worker, Pages configuration, and KV/D1 database bindings.

```toml
name = "my-cloudflare-worker"
main = "src/index.ts"
compatibility_date = "2024-03-01"

[vars]
  # Non-sensitive global environment variables
  ENVIRONMENT = "production"
  API_URL = "https://api.example.com"

[[kv_namespaces]]
  # Bind a Cloudflare KV namespace to read/write key-value data in code
  binding = "MY_KV"
  id = "your_kv_namespace_id"
```

## Verification Steps

1. Check current logged-in user and account privileges:
   ```bash
   wrangler whoami
   ```
2. Verify configuration file syntax correctness:
   ```bash
   wrangler types
   ```

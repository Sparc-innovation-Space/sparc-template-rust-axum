# Rust + Axum — a SPARC Cloud template

A web app in Rust with **Axum** (on Tokio): typed routes and fast responses.

```
src/main.rs                         the routes and the page
Cargo.toml                          the crate, the Rust version and the dependencies
Cargo.lock                          the exact version of every dependency (commit it)
sparc.json                          tells SPARC Cloud how to run this (port, health check)
```

## Run it on your computer

You need Rust 1.99 or newer installed.

```sh
cargo run
```

Then open http://localhost:8080 . The health check is http://localhost:8080/healthz .

## Deploy on SPARC Cloud

1. Dashboard → **Templates** → *Rust + Axum* → **Create my copy on GitHub**. GitHub opens: choose your account (or
   your startup's organization) and a repository name, then **Create repository**. The copy is yours: change anything.
2. Back in the dashboard: **I've created it** → pick your new repository (press **Refresh** if you don't see it).
3. Check the review screen (port 8080, health check `/healthz`) and press **Create**.
4. SPARC Cloud builds and deploys it. Every push to your repository builds a new version (see the app's
   **Auto-deploy** tab to deploy those automatically).

SPARC Cloud builds it **without a Dockerfile**: it reads the Cargo.toml project files, installs Rust 1.99 or newer with
Railpack, and runs it on port 8080 as user 1000 (not root). The build has 2 CPU and 4 GiB of memory.

## Change things

- Routes and pages: the file in the table above (`main.go`, `src/main.rs`, …).
- Add a dependency, then commit the lock file it changes (`go.sum`, `Cargo.lock`, `packages.lock.json`, `pom.xml`).
- Keep `/healthz`: without it the health check fails.
- Settings from the dashboard arrive as environment variables.

## Licence

MIT (see `LICENSE`). The copy you made is yours.

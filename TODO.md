# axum-lab

A Cargo workspace for learning Axum, with one crate per project.

| Order | Project | Mostly teaches |
|---|---|---|
| 1 | [webhook-inbox](webhook-inbox/TODO.md) | Routing, shared state, SQLx, live updates |
| 2 | [url-shortener](url-shortener/TODO.md) | CRUD, redirects, caching, rate limiting |
| 3 | [job-queue](job-queue/TODO.md) | Workers, `SKIP LOCKED`, retries, shutdown |

## Workspace setup

- [ ] Create the root `Cargo.toml` with only a `[workspace]` section: `resolver = "3"` and an empty `members` list
- [ ] Run `cargo init webhook-inbox` from this folder (`init`, not `new`, because the folder already exists)
- [ ] Check that `webhook-inbox` was added to `members`
- [ ] Add `[workspace.dependencies]` with axum, tokio and serde, after checking the current versions on crates.io
- [ ] Use them from the crate with `axum.workspace = true`
- [ ] Run `git init` and ignore `target/` and `.env`
- [ ] Run `cargo run -p webhook-inbox` and see it print something
- [ ] Repeat `cargo init` for the other projects when you start them

## Before every commit

- [ ] `cargo fmt --all`
- [ ] `cargo clippy --workspace --all-targets`
- [ ] `cargo test --workspace`

## Later, once two projects need the same code

- [ ] Move the shared code (error type, config, tracing setup) into its own crate
- [ ] Run fmt, clippy and tests in CI

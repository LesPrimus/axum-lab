# webhook-inbox

Create a unique URL, store every request sent to it, and watch them arrive live.

## 1. In-memory API

- [x] `GET /health` returns 200
- [x] `POST /bins` creates a bin and returns its ID
- [x] `GET /bins/{id}` returns the bin and its captured requests
- [x] Unknown bin returns 404
- [x] Keep the data in a `HashMap` behind `Arc<RwLock<...>>`, passed with `State`

**Done when:** you can create a bin and read it back with curl.

## 2. Capture requests

- [x] Accept any HTTP method on `/in/{id}`
- [x] Store method, query string, headers, body and time received
- [x] Handle bodies that aren't valid UTF-8
- [x] Return newest requests first

**Done when:** a real webhook, or a curl `POST`, shows up in the bin.

## 3. Postgres

- [x] Run Postgres locally
- [ ] Read `DATABASE_URL` from the environment
- [x] Write migrations for `bins` and `requests`
- [ ] Replace the `HashMap` with a SQLx `PgPool`
- [ ] Use `query!` or `query_as!` for compile-time checked SQL
- [ ] Add pagination to `GET /bins/{id}`

**Done when:** data survives a restart.

## 4. Errors and logging

- [ ] Define one `AppError` type and implement `IntoResponse` for it
- [ ] Use `?` in handlers, with no `unwrap()` left
- [ ] Log database errors, but don't show their details to the client
- [ ] Add `tracing` and log every request

**Done when:** stopping Postgres gives a clean 500 instead of a panic.

## 5. Live updates

- [ ] Send `NOTIFY` with the bin ID when a request is stored
- [ ] Listen in a background task with SQLx's `PgListener`
- [ ] Fan out to clients through a Tokio `broadcast` channel
- [ ] Stream to the client with Server-Sent Events on `GET /bins/{id}/events`
- [ ] Decide what happens when a slow client falls behind

**Done when:** `curl -N` on the events URL prints requests as they arrive.

## 6. Limits and tests

- [ ] Limit the body size
- [ ] Add a timeout with `tower-http`, making sure it doesn't cut off the event stream
- [ ] Delete bins older than 7 days in a background task
- [ ] Integration tests: create a bin, capture a request, unknown bin
- [ ] Shut down gracefully on Ctrl+C

**Done when:** `cargo test -p webhook-inbox` passes against a clean database.

## Extras

- [ ] Small HTML page to view a bin
- [ ] Replay a captured request to another URL (block private addresses)
- [ ] Custom response status and body per bin

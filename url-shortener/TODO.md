# url-shortener

Turn long URLs into short ones and count the clicks.

## 1. Basic version

- [ ] Write a migration for `links`: code, target URL, created at
- [ ] `POST /links` creates a link and returns the short code
- [ ] `GET /{code}` redirects to the target URL
- [ ] Unknown code returns 404
- [ ] Choose between a 301 and a 307 redirect, and write down why (think about click counts)

**Done when:** opening a short link in the browser takes you to the target.

## 2. Validation

- [ ] Accept only valid `http` and `https` URLs
- [ ] Allow a custom code, and return 409 if it's taken
- [ ] Retry when a generated code already exists
- [ ] Reserve codes that clash with your own routes, such as `links`

**Done when:** bad input always gives a clear 4xx response.

## 3. Click counts

- [ ] Count clicks in the database
- [ ] `GET /links/{code}/stats` returns the total and clicks per day
- [ ] Move counting off the request path with a Tokio `mpsc` channel and batched writes
- [ ] Write the remaining counts to the database on shutdown

**Done when:** redirects don't wait for the count to be saved.

## 4. Going further

- [ ] Cache popular links in memory
- [ ] Links that expire
- [ ] Rate limit link creation with `tower` middleware
- [ ] Protect creation with an API key, using a custom extractor
- [ ] Integration tests for create, redirect, conflict and expiry

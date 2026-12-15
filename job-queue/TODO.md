# job-queue

Submit jobs over HTTP and have background workers run them. This is the outbox pattern turned into a service.

## 1. API

- [ ] Write a migration for `jobs`: kind, payload, status, attempts, run at, locked at, last error
- [ ] `POST /jobs` adds a job and returns its ID
- [ ] `GET /jobs/{id}` returns its status
- [ ] `GET /jobs?status=failed` filters by status

**Done when:** you can add a job and see it as pending.

## 2. One worker

- [ ] Claim a job with `FOR UPDATE SKIP LOCKED`, mark it as running, and commit
- [ ] Run the job outside the transaction
- [ ] Mark it as done or failed
- [ ] Define a `JobHandler` trait, with one handler per kind of job
- [ ] Start with a simple job, such as sleeping or calling a URL

**Done when:** jobs go from pending to done without you doing anything.

## 3. Wake up quickly

- [ ] Call `pg_notify` when a job is added
- [ ] Wait in the worker with `PgListener`
- [ ] Keep polling every 30 seconds in case a notification is lost
- [ ] Run `LISTEN` before the first check of the table

**Done when:** jobs start almost at once, and still run if the worker was off when they were added.

## 4. Failures

- [ ] Retry with increasing delays, using `run at`
- [ ] Mark the job as dead after a maximum number of attempts
- [ ] Reclaim jobs whose worker crashed, using `locked at`
- [ ] Set a time limit per job
- [ ] `POST /jobs/{id}/retry` for dead jobs

**Done when:** killing the worker in the middle of a job doesn't lose it.

## 5. Several workers

- [ ] Run N jobs at once, limited by a `Semaphore`
- [ ] Test that two workers never claim the same pending job
- [ ] On Ctrl+C, stop claiming jobs and let the running ones finish

**Done when:** you can run two worker processes side by side.

## 6. Split into crates

- [ ] Separate the API and worker into two binaries
- [ ] Move the database code they share into a library crate
- [ ] Update the workspace `members`

## Extras

- [ ] Idempotency key, so the same job isn't added twice
- [ ] Recurring jobs
- [ ] Metrics: queue length, duration and failures

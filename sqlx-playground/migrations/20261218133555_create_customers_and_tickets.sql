CREATE TYPE ticket_status AS ENUM ('open', 'in_progress', 'resolved', 'closed');

CREATE TABLE customers (
                           id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
                           email       TEXT NOT NULL UNIQUE,
                           name        TEXT NOT NULL,
                           plan        TEXT NOT NULL DEFAULT 'free' CHECK (plan IN ('free', 'team', 'business')),
                           created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE tickets (
                         id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
                         customer_id  BIGINT NOT NULL REFERENCES customers (id),
                         title        TEXT NOT NULL CHECK (length(title) BETWEEN 1 AND 200),
                         body         TEXT,
                         status       ticket_status NOT NULL DEFAULT 'open',
                         priority     SMALLINT NOT NULL DEFAULT 3 CHECK (priority BETWEEN 1 AND 5),
                         assignee     TEXT,
                         created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
                         resolved_at  TIMESTAMPTZ
);

CREATE INDEX tickets_customer_idx ON tickets (customer_id);
CREATE INDEX tickets_open_idx ON tickets (priority, created_at) WHERE status = 'open';
-- Add migration script here

CREATE TABLE bins (
    id         uuid PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE requests (
    id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    bin_id      uuid NOT NULL REFERENCES bins(id) ON DELETE CASCADE,
    method      text NOT NULL,
    query       text,
    headers     jsonb NOT NULL,
    body        bytea NOT NULL,
    received_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX ON requests (bin_id, id DESC);

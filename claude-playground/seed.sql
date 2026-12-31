-- Sample data for claude-playground. Run it once against the axum-basics database.
WITH new_users AS (
    INSERT INTO users (name, email, created_at) VALUES
        ('Ada Lovelace', 'ada@example.com',   now() - interval '40 days'),
        ('Alan Turing',  'alan@example.com',  now() - interval '10 days'),
        ('Grace Hopper', 'grace@example.com', now() - interval '3 days'),
        ('Linus Test',   'linus@example.com', now())
    RETURNING id, email
)
INSERT INTO todos (user_id, title, completed)
SELECT u.id, t.title, t.completed
FROM new_users u
JOIN (VALUES
    ('ada@example.com',   'Write the first program', true),
    ('ada@example.com',   'Review the engine notes', false),
    ('ada@example.com',   'Reply to Charles',        false),
    ('alan@example.com',  'Finish the paper',        true),
    ('grace@example.com', 'Find the bug',            false),
    ('grace@example.com', 'Document the compiler',   false)
) AS t (email, title, completed) ON t.email = u.email::text;

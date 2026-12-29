-- NULL means the user has no password yet and cannot log in with one.
ALTER TABLE users ADD COLUMN password_hash TEXT;

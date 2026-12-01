-- When the user hid the session from worktrack (unix seconds); NULL = shown. A hidden session
-- shows again on its own once it has activity after this time (it was resumed).
ALTER TABLE sessions ADD COLUMN hidden_at INTEGER;

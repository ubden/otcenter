-- A second way into a device, only for its program: driver, port, options and user name as JSON.
ALTER TABLE device ADD COLUMN program TEXT;
ALTER TABLE device ADD COLUMN program_secret_id TEXT REFERENCES secret (id) ON DELETE SET NULL;

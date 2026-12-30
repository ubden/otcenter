-- What was told about a device and has not ended as far as anybody knows. NULL for states that
-- were stored before.
ALTER TABLE device_status ADD COLUMN told TEXT;

-- What waits for a person is looked for among all events, however old it is.
CREATE INDEX IF NOT EXISTS event_waiting ON event (id) WHERE acknowledged_at IS NULL AND severity <> 'info';

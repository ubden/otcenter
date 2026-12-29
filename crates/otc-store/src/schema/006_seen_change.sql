-- When a look found another program in the device than before. Only for devices whose program
-- OTCenter cannot read by itself: there a person has to bring the new version.
ALTER TABLE device_backup ADD COLUMN changed_at INTEGER;

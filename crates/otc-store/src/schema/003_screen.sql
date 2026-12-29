-- How the screen of a device is reached. Without a row the values of the library apply.
CREATE TABLE screen (
    device_id      TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    method         TEXT NOT NULL,
    -- Empty means the address of the device.
    host           TEXT NOT NULL DEFAULT '',
    port           INTEGER,
    -- Page on which the panel shows its screen itself.
    url            TEXT NOT NULL DEFAULT '',
    -- Connections the panel accepts at the same time.
    seats          INTEGER NOT NULL,
    view_secret    TEXT REFERENCES secret (id) ON DELETE SET NULL,
    control_secret TEXT REFERENCES secret (id) ON DELETE SET NULL
) STRICT, WITHOUT ROWID;

-- The secrets of a screen have no other owner.
CREATE TRIGGER screen_secrets AFTER DELETE ON screen BEGIN
    DELETE FROM secret WHERE id IN (OLD.view_secret, OLD.control_secret);
END;

-- What the last look at the screen server found.
CREATE TABLE screen_check (
    device_id TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    at        INTEGER NOT NULL,
    finding   TEXT NOT NULL,
    detail    TEXT NOT NULL,
    port      INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE screen_session (
    id         TEXT PRIMARY KEY,
    device_id  TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    user       TEXT NOT NULL,
    control    INTEGER NOT NULL,
    reason     TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    ended_at   INTEGER,
    ending     TEXT,
    -- Size of the recording in bytes; absent when there is none.
    recording  INTEGER
) STRICT;
CREATE INDEX screen_session_by_device ON screen_session (device_id, started_at DESC);

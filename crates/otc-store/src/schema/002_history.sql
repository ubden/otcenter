CREATE TABLE version (
    id           TEXT PRIMARY KEY,
    device_id    TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    number       INTEGER NOT NULL,
    -- 'device' was read from the device, 'project' holds engineering files from folders and uploads.
    stream       TEXT NOT NULL CHECK (stream IN ('device', 'project')),
    reason       TEXT NOT NULL,
    at           INTEGER NOT NULL,
    -- Empty when nobody knows who made the change.
    actor        TEXT NOT NULL DEFAULT '',
    note         TEXT NOT NULL DEFAULT '',
    commit_id    TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    reader       INTEGER NOT NULL,
    identity     TEXT,
    missing      TEXT NOT NULL DEFAULT '[]',
    restorable   INTEGER NOT NULL,
    protected    INTEGER NOT NULL,
    changes      TEXT NOT NULL,
    files        INTEGER NOT NULL,
    size         INTEGER NOT NULL,
    approved_by  TEXT,
    approved_at  INTEGER,
    UNIQUE (device_id, number)
) STRICT;

CREATE TABLE version_file (
    version_id TEXT NOT NULL REFERENCES version (id) ON DELETE CASCADE,
    path       TEXT NOT NULL,
    class      TEXT NOT NULL,
    format     TEXT NOT NULL,
    size       INTEGER NOT NULL,
    sha256     TEXT NOT NULL,
    -- Hash of the readable text; absent when the format cannot be compared.
    text_hash  TEXT,
    -- The vendor's protection hides a part of it.
    protected  INTEGER NOT NULL,
    PRIMARY KEY (version_id, path)
) STRICT, WITHOUT ROWID;
CREATE INDEX version_file_by_hash ON version_file (sha256);

-- What automatic backup knows about a device.
CREATE TABLE device_backup (
    device_id    TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    automatic    INTEGER NOT NULL DEFAULT 1,
    fingerprint  TEXT,
    -- Last comparison of the fingerprint, last complete reading, last attempt.
    checked_at   INTEGER,
    verified_at  INTEGER,
    tried_at     INTEGER,
    failures     INTEGER NOT NULL DEFAULT 0,
    error_kind   TEXT,
    error_text   TEXT
) STRICT, WITHOUT ROWID;

CREATE TABLE job (
    id          TEXT PRIMARY KEY,
    kind        TEXT NOT NULL,
    device_id   TEXT REFERENCES device (id) ON DELETE CASCADE,
    reason      TEXT NOT NULL,
    actor       TEXT NOT NULL,
    state       TEXT NOT NULL CHECK (state IN ('queued', 'running', 'done', 'failed')),
    done        INTEGER NOT NULL DEFAULT 0,
    total       INTEGER NOT NULL DEFAULT 0,
    step        TEXT NOT NULL DEFAULT '',
    error_kind  TEXT,
    error_text  TEXT,
    result      TEXT NOT NULL DEFAULT '{}',
    created_at  INTEGER NOT NULL,
    finished_at INTEGER
) STRICT;
CREATE INDEX job_by_time ON job (created_at DESC);

-- A helper on an engineering computer that reports project folders.
CREATE TABLE bridge (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    token_hash BLOB NOT NULL UNIQUE,
    created_at INTEGER NOT NULL,
    last_seen  INTEGER,
    host       TEXT NOT NULL DEFAULT '',
    version    TEXT NOT NULL DEFAULT ''
) STRICT;

-- A project folder or file whose changes become versions.
CREATE TABLE watch (
    id         TEXT PRIMARY KEY,
    device_id  TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    -- Absent when the server itself reaches the folder.
    bridge_id  TEXT REFERENCES bridge (id) ON DELETE CASCADE,
    path       TEXT NOT NULL,
    pattern    TEXT NOT NULL DEFAULT '',
    -- First folder of its files inside the version.
    prefix     TEXT NOT NULL,
    state      TEXT NOT NULL DEFAULT 'new' CHECK (state IN ('new', 'ok', 'waiting', 'error')),
    detail     TEXT NOT NULL DEFAULT '',
    checked_at INTEGER,
    changed_at INTEGER,
    created_at INTEGER NOT NULL,
    UNIQUE (device_id, prefix)
) STRICT;

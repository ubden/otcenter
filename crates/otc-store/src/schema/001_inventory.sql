CREATE TABLE setting (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE user (
    id            TEXT PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE COLLATE NOCASE,
    name          TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('viewer', 'operator', 'engineer', 'admin')),
    disabled      INTEGER NOT NULL DEFAULT 0,
    created_at    INTEGER NOT NULL
) STRICT;

CREATE TABLE session (
    token_hash BLOB PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES user (id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE secret (
    id         TEXT PRIMARY KEY,
    ciphertext BLOB NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE area (
    id          TEXT PRIMARY KEY,
    parent_id   TEXT REFERENCES area (id) ON DELETE RESTRICT,
    name        TEXT NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    -- Floor plan image (hash of the stored file) and the width it represents in millimetres.
    plan_image  TEXT,
    plan_width  REAL,
    plan_height REAL,
    created_at  INTEGER NOT NULL
) STRICT;

CREATE TABLE device (
    id           TEXT PRIMARY KEY,
    area_id      TEXT NOT NULL REFERENCES area (id) ON DELETE RESTRICT,
    model_id     TEXT NOT NULL,
    name         TEXT NOT NULL,
    asset_tag    TEXT NOT NULL DEFAULT '',
    note         TEXT NOT NULL DEFAULT '',
    driver       TEXT,
    host         TEXT NOT NULL DEFAULT '',
    port         INTEGER,
    options      TEXT NOT NULL DEFAULT '{}',
    username     TEXT NOT NULL DEFAULT '',
    secret_id    TEXT REFERENCES secret (id) ON DELETE SET NULL,
    poll_seconds INTEGER NOT NULL DEFAULT 15,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
) STRICT;
CREATE INDEX device_by_area ON device (area_id);

-- A device can stand on the drawing of its own area and on those of the areas above it.
CREATE TABLE placement (
    area_id   TEXT NOT NULL REFERENCES area (id) ON DELETE CASCADE,
    device_id TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    x         REAL NOT NULL,
    y         REAL NOT NULL,
    PRIMARY KEY (area_id, device_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE device_status (
    device_id   TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    condition   TEXT NOT NULL,
    mode        TEXT NOT NULL,
    latency_ms  INTEGER,
    error_kind  TEXT,
    error_text  TEXT,
    identity    TEXT,
    diagnostics TEXT NOT NULL DEFAULT '[]',
    metrics     TEXT NOT NULL DEFAULT '[]',
    checked_at  INTEGER NOT NULL,
    last_seen   INTEGER,
    since       INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE sample (
    device_id  TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    at         INTEGER NOT NULL,
    condition  TEXT NOT NULL,
    latency_ms INTEGER,
    PRIMARY KEY (device_id, at)
) STRICT, WITHOUT ROWID;

CREATE TABLE event (
    id              INTEGER PRIMARY KEY,
    at              INTEGER NOT NULL,
    device_id       TEXT REFERENCES device (id) ON DELETE CASCADE,
    kind            TEXT NOT NULL,
    severity        TEXT NOT NULL,
    data            TEXT NOT NULL DEFAULT '{}',
    acknowledged_by TEXT,
    acknowledged_at INTEGER
) STRICT;
CREATE INDEX event_by_time ON event (at DESC);
CREATE INDEX event_by_device ON event (device_id, at DESC);

-- Each row carries the hash of the previous one, so a removed or edited row is detectable.
CREATE TABLE audit (
    id        INTEGER PRIMARY KEY,
    at        INTEGER NOT NULL,
    actor     TEXT NOT NULL,
    action    TEXT NOT NULL,
    target    TEXT NOT NULL,
    detail    TEXT NOT NULL,
    prev_hash TEXT NOT NULL,
    hash      TEXT NOT NULL
) STRICT;

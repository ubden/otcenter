-- The way to the data files of a panel: recipes, alarms and history. They are never a backup
-- of its project, so they have tables of their own and no version.
CREATE TABLE data_way (
    device_id    TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    driver       TEXT NOT NULL,
    port         INTEGER,
    options      TEXT NOT NULL,
    username     TEXT NOT NULL,
    secret_id    TEXT REFERENCES secret (id) ON DELETE SET NULL,
    enabled      INTEGER NOT NULL,
    every_hours  INTEGER NOT NULL,
    -- NULL keeps the logs for good.
    keep_days    INTEGER,
    -- A JSON list. A file is a recipe when its folder or its name holds one of these words.
    recipe_words TEXT NOT NULL,
    log_events   INTEGER NOT NULL,
    -- When it is fetched by itself again; NULL waits for a person.
    due_at       INTEGER,
    tried_at     INTEGER,
    done_at      INTEGER,
    failures     INTEGER NOT NULL DEFAULT 0,
    error_code   TEXT,
    error_text   TEXT,
    -- What stayed out the last time, as JSON.
    gaps         TEXT NOT NULL DEFAULT '[]'
) STRICT, WITHOUT ROWID;

CREATE TRIGGER data_way_secret AFTER DELETE ON data_way BEGIN
    DELETE FROM secret WHERE id = OLD.secret_id;
END;

-- At another address the old failure says nothing.
CREATE TRIGGER data_way_moved AFTER UPDATE OF host ON device WHEN OLD.host <> NEW.host BEGIN
    UPDATE data_way SET failures = 0, error_code = NULL, error_text = NULL,
           due_at = CASE WHEN enabled THEN CAST(unixepoch('subsec') * 1000 AS INTEGER) END
    WHERE device_id = NEW.id;
END;

-- A file on the panel as it was seen the last time. Names that differ only in capital letters
-- are different files.
CREATE TABLE data_file (
    id        TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    path      TEXT NOT NULL,
    kind      TEXT NOT NULL,
    -- As the panel listed it. An unchanged log is not fetched again, even if it was deleted here.
    size      INTEGER,
    date      TEXT NOT NULL,
    sha256    TEXT NOT NULL,
    seen_at   INTEGER NOT NULL,
    fetched_at INTEGER NOT NULL,
    -- When it was no longer on the panel.
    gone_at   INTEGER,
    UNIQUE (device_id, path)
) STRICT;

-- What a file held, the newest last. The bytes lie in the object store.
CREATE TABLE data_content (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    file_id TEXT NOT NULL REFERENCES data_file (id) ON DELETE CASCADE,
    at      INTEGER NOT NULL,
    sha256  TEXT NOT NULL,
    size    INTEGER NOT NULL,
    -- A content that came as a recipe is kept for good, whatever the file is called later.
    kind    TEXT NOT NULL,
    is_text INTEGER NOT NULL
) STRICT;
CREATE INDEX data_content_by_file ON data_content (file_id, id);
CREATE INDEX data_content_by_hash ON data_content (sha256);
CREATE INDEX data_content_by_age ON data_content (kind, at);

-- Contents that may no longer be needed by anybody. Also a new one is written down here before
-- its bytes are stored, so that nothing is left over when the server ends in between.
CREATE TABLE data_trash (
    sha256 TEXT PRIMARY KEY,
    at     INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TRIGGER data_content_trash AFTER DELETE ON data_content BEGIN
    INSERT INTO data_trash (sha256, at) VALUES (OLD.sha256, CAST(unixepoch('subsec') * 1000 AS INTEGER))
    ON CONFLICT (sha256) DO UPDATE SET at = excluded.at;
END;

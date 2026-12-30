-- Second copies of everything, on another disk or another computer.
CREATE TABLE copy_target (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL,
    path        TEXT NOT NULL,
    username    TEXT NOT NULL DEFAULT '',
    secret_id   TEXT REFERENCES secret (id) ON DELETE SET NULL,
    -- What goes along besides the programs.
    images      INTEGER NOT NULL,
    screens     INTEGER NOT NULL,
    -- Minutes after local midnight.
    daily_at    INTEGER NOT NULL,
    enabled     INTEGER NOT NULL,
    -- Being without a good copy counts from here when there never was one.
    since       INTEGER NOT NULL,
    -- A person who switches a target on confirms that this computer writes there. The mark
    -- lasts until it has done so.
    switched_on INTEGER NOT NULL DEFAULT 0,
    takes_over  INTEGER NOT NULL DEFAULT 0,
    -- NULL when nobody can tell.
    same_disk   INTEGER,
    free        INTEGER,
    total       INTEGER,
    -- Last attempt, last complete copy, the moment that copy shows, last complete look at the files.
    tried_at    INTEGER,
    done_at     INTEGER,
    shows_at    INTEGER,
    full_at     INTEGER,
    -- First attempt since the last complete copy, however it ended.
    trying_since INTEGER,
    -- Somebody wants a copy although there is no new version.
    wanted_at   INTEGER,
    -- Not tried by itself before.
    wait_until  INTEGER NOT NULL DEFAULT 0,
    failures    INTEGER NOT NULL DEFAULT 0,
    error_code  TEXT,
    error_text  TEXT,
    -- When everybody was told that there is no good copy.
    alarm_at    INTEGER,
    -- Last time older files were read again, and what all these looks found together.
    checked_at  INTEGER,
    -- What keeps this from being completed. A copy does not look at the same files, so a good
    -- one says nothing about it.
    check_error_code TEXT,
    check_error_text TEXT,
    check_failures   INTEGER NOT NULL DEFAULT 0,
    check_wait_until INTEGER NOT NULL DEFAULT 0,
    damaged     INTEGER NOT NULL DEFAULT 0,
    repaired    INTEGER NOT NULL DEFAULT 0,
    -- Files that are damaged here and there, as of the last copy.
    lost        INTEGER NOT NULL DEFAULT 0
) STRICT;

-- As the recording was when its session ended. NULL for those from before this was kept.
ALTER TABLE screen_session ADD COLUMN recording_sha256 TEXT;

-- The password of a target has no other owner.
CREATE TRIGGER copy_target_secret AFTER DELETE ON copy_target BEGIN
    DELETE FROM secret WHERE id = OLD.secret_id;
END;

-- Every file that was written to a target, read back and found equal.
CREATE TABLE copy_file (
    target_id  TEXT NOT NULL REFERENCES copy_target (id) ON DELETE CASCADE,
    path       TEXT NOT NULL,
    size       INTEGER NOT NULL,
    sha256     TEXT NOT NULL,
    checked_at INTEGER NOT NULL,
    PRIMARY KEY (target_id, path)
) STRICT, WITHOUT ROWID;
CREATE INDEX copy_file_by_check ON copy_file (target_id, checked_at);

-- How far the history of a device has reached a target.
CREATE TABLE copy_history (
    target_id TEXT NOT NULL REFERENCES copy_target (id) ON DELETE CASCADE,
    device_id TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    stream    TEXT NOT NULL,
    number    INTEGER NOT NULL,
    commit_id TEXT NOT NULL,
    PRIMARY KEY (target_id, device_id, stream)
) STRICT, WITHOUT ROWID;

-- Bit by bit copies of memory cards. The files lie in the backup folder under
-- images/<device>/<id>.img, each with its check values beside it.
CREATE TABLE card_image (
    id         TEXT PRIMARY KEY,
    device_id  TEXT NOT NULL REFERENCES device (id) ON DELETE CASCADE,
    at         INTEGER NOT NULL,
    actor      TEXT NOT NULL,
    -- 'before_write' is what was on a card before another image was written to it.
    origin     TEXT NOT NULL CHECK (origin IN ('card', 'upload', 'before_write')),
    size       INTEGER NOT NULL,
    sha256     TEXT NOT NULL,
    -- Start and length of areas that could not be read.
    unreadable TEXT NOT NULL DEFAULT '[]',
    -- Name of the card or reader, or of the uploaded file.
    card       TEXT NOT NULL,
    content    TEXT,
    note       TEXT NOT NULL DEFAULT '',
    -- Last time it was written to a card and read back without a difference.
    proven_at  INTEGER,
    proven_by  TEXT
) STRICT;
CREATE INDEX card_image_by_device ON card_image (device_id, at DESC);

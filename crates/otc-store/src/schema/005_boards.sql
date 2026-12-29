-- Boards into which OTCenter loads programs over the network.
CREATE TABLE board (
    device_id   TEXT PRIMARY KEY REFERENCES device (id) ON DELETE CASCADE,
    -- Address of the first board that answered for this device. Another one is another board.
    mac         TEXT NOT NULL,
    -- Number of the last signed job. A board refuses every number that is not higher.
    load_number INTEGER NOT NULL DEFAULT 0,
    -- What the board called its program at `seen_at`; absent when nobody knows what it runs.
    elf         TEXT,
    -- The version that holds this program; absent when none does.
    version_id  TEXT REFERENCES version (id) ON DELETE SET NULL,
    seen_at     INTEGER NOT NULL
) STRICT;

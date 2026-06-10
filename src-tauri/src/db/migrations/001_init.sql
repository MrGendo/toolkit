-- Clipboard history table
CREATE TABLE IF NOT EXISTS clipboard (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    content_type TEXT NOT NULL DEFAULT 'text',
    text_content TEXT,
    image_path   TEXT,
    image_hash   INTEGER,
    created_at   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    pinned       INTEGER NOT NULL DEFAULT 0,
    search_text  TEXT GENERATED ALWAYS AS (COALESCE(text_content, '')) STORED
);

-- FTS5 full-text search for clipboard
CREATE VIRTUAL TABLE IF NOT EXISTS clipboard_fts USING fts5(
    search_text,
    content='clipboard',
    content_rowid='id',
    tokenize='unicode61'
);

CREATE TRIGGER IF NOT EXISTS clipboard_ai AFTER INSERT ON clipboard BEGIN
    INSERT INTO clipboard_fts(rowid, search_text) VALUES (new.id, new.search_text);
END;

CREATE TRIGGER IF NOT EXISTS clipboard_ad AFTER DELETE ON clipboard BEGIN
    INSERT INTO clipboard_fts(clipboard_fts, rowid, search_text) VALUES('delete', old.id, old.search_text);
END;

CREATE INDEX IF NOT EXISTS idx_clipboard_created ON clipboard(created_at DESC);

-- Flash notes table
CREATE TABLE IF NOT EXISTS flash_notes (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    content    TEXT NOT NULL,
    tags       TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    exported   INTEGER NOT NULL DEFAULT 0,
    api_sent   INTEGER NOT NULL DEFAULT 0
);

CREATE VIRTUAL TABLE IF NOT EXISTS flash_notes_fts USING fts5(
    content,
    content='flash_notes',
    content_rowid='id',
    tokenize='unicode61'
);

CREATE TRIGGER IF NOT EXISTS flash_notes_ai AFTER INSERT ON flash_notes BEGIN
    INSERT INTO flash_notes_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS flash_notes_ad AFTER DELETE ON flash_notes BEGIN
    INSERT INTO flash_notes_fts(flash_notes_fts, rowid, content) VALUES('delete', old.id, old.content);
END;

-- Snippets table
CREATE TABLE IF NOT EXISTS snippets (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT NOT NULL,
    language    TEXT NOT NULL DEFAULT 'text',
    content     TEXT NOT NULL,
    shortcut    TEXT,
    category    TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE VIRTUAL TABLE IF NOT EXISTS snippets_fts USING fts5(
    title, content,
    content='snippets',
    content_rowid='id',
    tokenize='unicode61'
);

CREATE TRIGGER IF NOT EXISTS snippets_ai AFTER INSERT ON snippets BEGIN
    INSERT INTO snippets_fts(rowid, title, content) VALUES (new.id, new.title, new.content);
END;

CREATE TRIGGER IF NOT EXISTS snippets_ad AFTER DELETE ON snippets BEGIN
    INSERT INTO snippets_fts(snippets_fts, rowid, title, content) VALUES('delete', old.id, old.title, old.content);
END;

-- Pomodoro timer sessions log
CREATE TABLE IF NOT EXISTS pomodoro_sessions (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    mode        TEXT NOT NULL DEFAULT 'focus',
    duration    INTEGER NOT NULL DEFAULT 1500,
    started_at  TEXT NOT NULL,
    ended_at    TEXT,
    completed   INTEGER NOT NULL DEFAULT 0
);

-- Settings table (key-value)
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Default settings
INSERT OR IGNORE INTO settings (key, value) VALUES
    ('clipboard_max_records', '100'),
    ('pomodoro_focus_minutes', '25'),
    ('pomodoro_short_break_minutes', '5'),
    ('pomodoro_long_break_minutes', '15'),
    ('pomodoro_long_break_interval', '4'),
    ('note_api_endpoint', ''),
    ('note_api_token', '');

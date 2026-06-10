-- FTS5 UPDATE trigger for flash_notes (INSERT and DELETE triggers exist, UPDATE was missing)
CREATE TRIGGER IF NOT EXISTS flash_notes_au AFTER UPDATE ON flash_notes BEGIN
    INSERT INTO flash_notes_fts(flash_notes_fts, rowid, content) VALUES('delete', old.id, old.content);
    INSERT INTO flash_notes_fts(rowid, content) VALUES(new.id, new.content);
END;

-- FTS5 UPDATE trigger for snippets (INSERT and DELETE triggers exist, UPDATE was missing)
CREATE TRIGGER IF NOT EXISTS snippets_au AFTER UPDATE ON snippets BEGIN
    INSERT INTO snippets_fts(snippets_fts, rowid, title, content) VALUES('delete', old.id, old.title, old.content);
    INSERT INTO snippets_fts(rowid, title, content) VALUES(new.id, new.title, new.content);
END;

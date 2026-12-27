-- Borrado lógico: NULL significa que el paciente está activo.
ALTER TABLE patients ADD COLUMN archived_at TEXT;

-- Quién cambió qué, cuándo y cómo estaba antes.
CREATE TABLE audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT NOT NULL,
    action TEXT NOT NULL,
    entity TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    old_value TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id)
);
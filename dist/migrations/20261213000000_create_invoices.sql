CREATE TABLE invoices (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    client_id TEXT NOT NULL, -- A quién se le cobra (Dueño)
    amount REAL NOT NULL, -- Monto total
    status TEXT NOT NULL DEFAULT 'pending', -- pending (pendiente), paid (pagada), cancelled (anulada)
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE,
    FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE
);
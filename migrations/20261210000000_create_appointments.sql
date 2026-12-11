CREATE TABLE appointments (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    patient_id TEXT NOT NULL,
    scheduled_start TEXT NOT NULL, -- Fecha y hora en formato ISO (YYYY-MM-DD HH:MM)
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, completed, cancelled
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE,
    FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE CASCADE
);
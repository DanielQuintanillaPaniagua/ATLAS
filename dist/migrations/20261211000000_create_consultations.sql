CREATE TABLE consultations (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    patient_id TEXT NOT NULL,
    veterinarian_id TEXT NOT NULL, -- El usuario que atiende
    consultation_date TEXT NOT NULL DEFAULT (datetime('now')),
    reason TEXT NOT NULL,
    diagnosis TEXT,
    weight REAL,
    notes TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE,
    FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE CASCADE,
    FOREIGN KEY (veterinarian_id) REFERENCES users(id) ON DELETE CASCADE
);
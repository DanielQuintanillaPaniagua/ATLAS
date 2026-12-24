-- Tabla de Dueños (Clientes)
CREATE TABLE clients (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    full_name TEXT NOT NULL,
    phone TEXT,
    email TEXT,
    address TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE
);

-- Tabla de relación (Muchos a Muchos)
CREATE TABLE patient_owners (
    patient_id TEXT NOT NULL,
    client_id TEXT NOT NULL,
    is_primary BOOLEAN NOT NULL DEFAULT 1, -- Si es el dueño principal
    PRIMARY KEY (patient_id, client_id),
    FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE CASCADE,
    FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE
);
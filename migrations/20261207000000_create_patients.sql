-- Catálogo de Especies (Perro, Gato, etc.)
CREATE TABLE species (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE
);

-- Insertamos las especies básicas por defecto
INSERT INTO species (id, name) VALUES ('sp_dog', 'Perro');
INSERT INTO species (id, name) VALUES ('sp_cat', 'Gato');

-- Tabla de Pacientes
CREATE TABLE patients (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    name TEXT NOT NULL,
    species_id TEXT NOT NULL,
    breed TEXT, -- Raza (por ahora texto libre)
    sex TEXT CHECK(sex IN ('M', 'H')), -- Macho o Hembra
    birth_date TEXT, -- Fecha de nacimiento (YYYY-MM-DD)
    weight REAL, -- Peso en kg
    status TEXT NOT NULL DEFAULT 'active',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE,
    FOREIGN KEY (species_id) REFERENCES species(id)
);
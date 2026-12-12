CREATE TABLE products (
    id TEXT PRIMARY KEY NOT NULL,
    organization_id TEXT NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL, -- 'medicamento', 'vacuna', 'alimento', 'insumo'
    sku TEXT, -- Código de barras o interno
    price REAL NOT NULL DEFAULT 0, -- Precio de venta
    stock INTEGER NOT NULL DEFAULT 0, -- Existencias actuales
    min_stock INTEGER NOT NULL DEFAULT 5, -- Alerta de stock bajo
    expiration_date TEXT, -- Fecha de caducidad (opcional por ahora)
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE CASCADE
);
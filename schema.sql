-- 1. Tabla de Usuarios
CREATE TABLE usuarios (
    id SERIAL PRIMARY KEY,
    nombre VARCHAR(100) NOT NULL,
    correo VARCHAR(100) UNIQUE NOT NULL,
    rol VARCHAR(50) NOT NULL
);

-- 2. Tabla de Categorías
CREATE TABLE categorias (
    id SERIAL PRIMARY KEY,
    nombre VARCHAR(100) NOT NULL,
    descripcion TEXT
);

-- 3. Tabla de Productos (relacionada con Categorías)
CREATE TABLE productos (
    id SERIAL PRIMARY KEY,
    nombre VARCHAR(100) NOT NULL,
    precio DOUBLE PRECISION NOT NULL CHECK (precio > 0),
    stock INT NOT NULL CHECK (stock >= 0),
    categoria_id INT NOT NULL REFERENCES categorias(id) ON DELETE RESTRICT
);

-- 4. Tabla de Ventas (relacionada con Usuarios y Productos)
CREATE TABLE ventas (
    id SERIAL PRIMARY KEY,
    usuario_id INT NOT NULL REFERENCES usuarios(id) ON DELETE RESTRICT,
    producto_id INT NOT NULL REFERENCES productos(id) ON DELETE RESTRICT,
    cantidad INT NOT NULL CHECK (cantidad > 0),
    total DOUBLE PRECISION NOT NULL,
    fecha TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Datos de prueba iniciales
INSERT INTO usuarios (nombre, correo, rol) VALUES
('Pedro Sanchez', 'pedro@correo.com', 'Admin'),
('Ana Gomez', 'ana@correo.com', 'Vendedor');

INSERT INTO categorias (nombre, descripcion) VALUES
('Redes', 'Equipos de cableado estructurado y switches'),
('Seguridad', 'Camaras CCTV y controles de acceso');

INSERT INTO productos (nombre, precio, stock, categoria_id) VALUES
('Cable UTP Cat6', 120.50, 15, 1),
('Camara IP 4MP', 65.00, 20, 2);
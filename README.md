# Sistema de Gestión de Inventario y Ventas (CRUD en Rust + PostgreSQL)

Proyecto desarrollado en **Rust** con conexión a base de datos relacional **PostgreSQL** para la asignatura *Paradigma de Programación 2* (IUTEPAL).

## Estructura de la Base de Datos (4 Tablas Relacionales)
1. **usuarios**: Registro de usuarios del sistema (ID, nombre, correo, rol).
2. **categorias**: Clasificación de los productos (ID, nombre, descripción).
3. **productos**: Catálogo de inventario vinculado a `categorias` mediante llave foránea (`categoria_id`).
4. **ventas**: Registro transaccional vinculado a `usuarios` (`usuario_id`) y `productos` (`producto_id`), con cálculo automático de monto total y fecha.

## Requisitos Previos
- Rust y Cargo instalados.
- PostgreSQL instalado y en ejecución.

## Instalación y Ejecución
1. Crea una base de datos en PostgreSQL llamada `inventario_rust_db`.
2. Ejecuta el script `schema.sql` incluido en este repositorio para crear las 4 tablas y los datos de prueba.
3. Configura tus credenciales de PostgreSQL en `src/db.rs`.
4. Ejecuta el proyecto desde la terminal con: `cargo run`

## Autor
- **Pedro José Sánchez Montoya**

use postgres::Client;
use std::io::{self, Write};

pub fn leer_texto(mensaje: &str) -> String {
    print!("{}", mensaje);
    io::stdout().flush().unwrap();
    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).unwrap();
    entrada.trim().to_string()
}

// ==================== 1. CRUD USUARIOS ====================
pub fn menu_usuarios(client: &mut Client) {
    loop {
        println!("\n--- GESTIÓN DE USUARIOS ---");
        println!("1. Listar usuarios");
        println!("2. Crear usuario");
        println!("3. Actualizar usuario");
        println!("4. Eliminar usuario");
        println!("0. Volver");

        match leer_texto("Opción: ").as_str() {
            "1" => {
                match client.query("SELECT id, nombre, correo, rol FROM usuarios ORDER BY id", &[]) {
                    Ok(rows) => {
                        println!("\nID | Nombre | Correo | Rol");
                        for row in rows {
                            let id: i32 = row.get(0);
                            let nombre: String = row.get(1);
                            let correo: String = row.get(2);
                            let rol: String = row.get(3);
                            println!("{} | {} | {} | {}", id, nombre, correo, rol);
                        }
                    }
                    Err(e) => println!("Error al listar: {}", e),
                }
            }
            "2" => {
                let nombre = leer_texto("Nombre: ");
                let correo = leer_texto("Correo: ");
                let rol = leer_texto("Rol (Admin/Vendedor): ");
                match client.execute(
                    "INSERT INTO usuarios (nombre, correo, rol) VALUES ($1, $2, $3)",
                    &[&nombre, &correo, &rol],
                ) {
                    Ok(_) => println!("Usuario creado exitosamente."),
                    Err(e) => println!("Error al crear: {}", e),
                }
            }
            "3" => {
                let id: i32 = leer_texto("ID del usuario a actualizar: ").parse().unwrap_or(0);
                let nombre = leer_texto("Nuevo nombre: ");
                let correo = leer_texto("Nuevo correo: ");
                let rol = leer_texto("Nuevo rol: ");
                match client.execute(
                    "UPDATE usuarios SET nombre = $1, correo = $2, rol = $3 WHERE id = $4",
                    &[&nombre, &correo, &rol, &id],
                ) {
                    Ok(n) if n > 0 => println!("Usuario actualizado."),
                    Ok(_) => println!("No se encontró un usuario con ese ID."),
                    Err(e) => println!("Error al actualizar: {}", e),
                }
            }
            "4" => {
                let id: i32 = leer_texto("ID del usuario a eliminar: ").parse().unwrap_or(0);
                match client.execute("DELETE FROM usuarios WHERE id = $1", &[&id]) {
                    Ok(n) if n > 0 => println!("Usuario eliminado."),
                    Ok(_) => println!("No se encontró un usuario con ese ID."),
                    Err(e) => println!("Error al eliminar (puede tener ventas asociadas): {}", e),
                }
            }
            "0" => break,
            _ => println!("Opción no válida."),
        }
    }
}

// ==================== 2. CRUD CATEGORÍAS ====================
pub fn menu_categorias(client: &mut Client) {
    loop {
        println!("\n--- GESTIÓN DE CATEGORÍAS ---");
        println!("1. Listar categorías");
        println!("2. Crear categoría");
        println!("3. Actualizar categoría");
        println!("4. Eliminar categoría");
        println!("0. Volver");

        match leer_texto("Opción: ").as_str() {
            "1" => {
                match client.query("SELECT id, nombre, COALESCE(descripcion, '') FROM categorias ORDER BY id", &[]) {
                    Ok(rows) => {
                        println!("\nID | Nombre | Descripción");
                        for row in rows {
                            let id: i32 = row.get(0);
                            let nombre: String = row.get(1);
                            let desc: String = row.get(2);
                            println!("{} | {} | {}", id, nombre, desc);
                        }
                    }
                    Err(e) => println!("Error al listar: {}", e),
                }
            }
            "2" => {
                let nombre = leer_texto("Nombre: ");
                let desc = leer_texto("Descripción: ");
                match client.execute(
                    "INSERT INTO categorias (nombre, descripcion) VALUES ($1, $2)",
                    &[&nombre, &desc],
                ) {
                    Ok(_) => println!("Categoría creada exitosamente."),
                    Err(e) => println!("Error al crear: {}", e),
                }
            }
            "3" => {
                let id: i32 = leer_texto("ID de la categoría a actualizar: ").parse().unwrap_or(0);
                let nombre = leer_texto("Nuevo nombre: ");
                let desc = leer_texto("Nueva descripción: ");
                match client.execute(
                    "UPDATE categorias SET nombre = $1, descripcion = $2 WHERE id = $3",
                    &[&nombre, &desc, &id],
                ) {
                    Ok(n) if n > 0 => println!("Categoría actualizada."),
                    Ok(_) => println!("No se encontró una categoría con ese ID."),
                    Err(e) => println!("Error al actualizar: {}", e),
                }
            }
            "4" => {
                let id: i32 = leer_texto("ID de la categoría a eliminar: ").parse().unwrap_or(0);
                match client.execute("DELETE FROM categorias WHERE id = $1", &[&id]) {
                    Ok(n) if n > 0 => println!("Categoría eliminada."),
                    Ok(_) => println!("No se encontró una categoría con ese ID."),
                    Err(e) => println!("Error al eliminar (puede tener productos asociados): {}", e),
                }
            }
            "0" => break,
            _ => println!("Opción no válida."),
        }
    }
}

// ==================== 3. CRUD PRODUCTOS ====================
pub fn menu_productos(client: &mut Client) {
    loop {
        println!("\n--- GESTIÓN DE PRODUCTOS ---");
        println!("1. Listar productos");
        println!("2. Crear producto");
        println!("3. Actualizar producto");
        println!("4. Eliminar producto");
        println!("0. Volver");

        match leer_texto("Opción: ").as_str() {
            "1" => {
                let sql = "SELECT p.id, p.nombre, p.precio, p.stock, c.nombre 
                           FROM productos p 
                           JOIN categorias c ON p.categoria_id = c.id 
                           ORDER BY p.id";
                match client.query(sql, &[]) {
                    Ok(rows) => {
                        println!("\nID | Producto | Precio | Stock | Categoría");
                        for row in rows {
                            let id: i32 = row.get(0);
                            let nombre: String = row.get(1);
                            let precio: f64 = row.get(2);
                            let stock: i32 = row.get(3);
                            let cat: String = row.get(4);
                            println!("{} | {} | ${:.2} | {} | {}", id, nombre, precio, stock, cat);
                        }
                    }
                    Err(e) => println!("Error al listar: {}", e),
                }
            }
            "2" => {
                let nombre = leer_texto("Nombre del producto: ");
                let precio: f64 = leer_texto("Precio: ").parse().unwrap_or(0.0);
                let stock: i32 = leer_texto("Stock inicial: ").parse().unwrap_or(0);
                let cat_id: i32 = leer_texto("ID de la categoría: ").parse().unwrap_or(0);
                match client.execute(
                    "INSERT INTO productos (nombre, precio, stock, categoria_id) VALUES ($1, $2, $3, $4)",
                    &[&nombre, &precio, &stock, &cat_id],
                ) {
                    Ok(_) => println!("Producto creado exitosamente."),
                    Err(e) => println!("Error al crear (verifica precio > 0 y que la categoría exista): {}", e),
                }
            }
            "3" => {
                let id: i32 = leer_texto("ID del producto a actualizar: ").parse().unwrap_or(0);
                let nombre = leer_texto("Nuevo nombre: ");
                let precio: f64 = leer_texto("Nuevo precio: ").parse().unwrap_or(0.0);
                let stock: i32 = leer_texto("Nuevo stock: ").parse().unwrap_or(0);
                let cat_id: i32 = leer_texto("Nuevo ID de categoría: ").parse().unwrap_or(0);
                match client.execute(
                    "UPDATE productos SET nombre = $1, precio = $2, stock = $3, categoria_id = $4 WHERE id = $5",
                    &[&nombre, &precio, &stock, &cat_id, &id],
                ) {
                    Ok(n) if n > 0 => println!("Producto actualizado."),
                    Ok(_) => println!("No se encontró un producto con ese ID."),
                    Err(e) => println!("Error al actualizar: {}", e),
                }
            }
            "4" => {
                let id: i32 = leer_texto("ID del producto a eliminar: ").parse().unwrap_or(0);
                match client.execute("DELETE FROM productos WHERE id = $1", &[&id]) {
                    Ok(n) if n > 0 => println!("Producto eliminado."),
                    Ok(_) => println!("No se encontró un producto con ese ID."),
                    Err(e) => println!("Error al eliminar (puede tener ventas asociadas): {}", e),
                }
            }
            "0" => break,
            _ => println!("Opción no válida."),
        }
    }
}

// ==================== 4. CRUD VENTAS ====================
pub fn menu_ventas(client: &mut Client) {
    loop {
        println!("\n--- GESTIÓN DE VENTAS ---");
        println!("1. Listar ventas");
        println!("2. Registrar venta");
        println!("3. Actualizar cantidad de venta");
        println!("4. Eliminar venta");
        println!("0. Volver");

        match leer_texto("Opción: ").as_str() {
            "1" => {
                let sql = "SELECT v.id, u.nombre, p.nombre, v.cantidad, v.total, TO_CHAR(v.fecha, 'YYYY-MM-DD HH24:MI')
                           FROM ventas v
                           JOIN usuarios u ON v.usuario_id = u.id
                           JOIN productos p ON v.producto_id = p.id
                           ORDER BY v.id";
                match client.query(sql, &[]) {
                    Ok(rows) => {
                        println!("\nID | Usuario | Producto | Cantidad | Total | Fecha");
                        for row in rows {
                            let id: i32 = row.get(0);
                            let usuario: String = row.get(1);
                            let producto: String = row.get(2);
                            let cantidad: i32 = row.get(3);
                            let total: f64 = row.get(4);
                            let fecha: String = row.get(5);
                            println!("{} | {} | {} | {} | ${:.2} | {}", id, usuario, producto, cantidad, total, fecha);
                        }
                    }
                    Err(e) => println!("Error al listar: {}", e),
                }
            }
            "2" => {
                let usuario_id: i32 = leer_texto("ID del usuario: ").parse().unwrap_or(0);
                let producto_id: i32 = leer_texto("ID del producto: ").parse().unwrap_or(0);
                let cantidad: i32 = leer_texto("Cantidad: ").parse().unwrap_or(0);

                match client.query_one("SELECT precio FROM productos WHERE id = $1", &[&producto_id]) {
                    Ok(row) => {
                        let precio: f64 = row.get(0);
                        let total = precio * (cantidad as f64);
                        match client.execute(
                            "INSERT INTO ventas (usuario_id, producto_id, cantidad, total) VALUES ($1, $2, $3, $4)",
                            &[&usuario_id, &producto_id, &cantidad, &total],
                        ) {
                            Ok(_) => println!("Venta registrada. Total: ${:.2}", total),
                            Err(e) => println!("Error al registrar venta: {}", e),
                        }
                    }
                    Err(_) => println!("Error: No existe un producto con el ID {}.", producto_id),
                }
            }
            "3" => {
                let id: i32 = leer_texto("ID de la venta a actualizar: ").parse().unwrap_or(0);
                let nueva_cantidad: i32 = leer_texto("Nueva cantidad: ").parse().unwrap_or(0);

                let sql_precio = "SELECT p.precio FROM ventas v JOIN productos p ON v.producto_id = p.id WHERE v.id = $1";
                match client.query_one(sql_precio, &[&id]) {
                    Ok(row) => {
                        let precio: f64 = row.get(0);
                        let nuevo_total = precio * (nueva_cantidad as f64);
                        match client.execute(
                            "UPDATE ventas SET cantidad = $1, total = $2 WHERE id = $3",
                            &[&nueva_cantidad, &nuevo_total, &id],
                        ) {
                            Ok(_) => println!("Venta actualizada. Nuevo total: ${:.2}", nuevo_total),
                            Err(e) => println!("Error al actualizar: {}", e),
                        }
                    }
                    Err(_) => println!("No se encontró una venta con ese ID."),
                }
            }
            "4" => {
                let id: i32 = leer_texto("ID de la venta a eliminar: ").parse().unwrap_or(0);
                match client.execute("DELETE FROM ventas WHERE id = $1", &[&id]) {
                    Ok(n) if n > 0 => println!("Venta eliminada."),
                    Ok(_) => println!("No se encontró una venta con ese ID."),
                    Err(e) => println!("Error al eliminar: {}", e),
                }
            }
            "0" => break,
            _ => println!("Opción no válida."),
        }
    }
}
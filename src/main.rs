mod crud;
mod db;

fn main() {
    let mut client = match db::conectar() {
        Ok(c) => {
            println!("Conexión exitosa a PostgreSQL.");
            c
        }
        Err(e) => {
            eprintln!("Error al conectar con PostgreSQL: {}", e);
            return;
        }
    };

    loop {
        println!("\n========================================");
        println!("  SISTEMA DE INVENTARIO Y VENTAS (RUST) ");
        println!("========================================");
        println!("1. Usuarios");
        println!("2. Categorías");
        println!("3. Productos");
        println!("4. Ventas");
        println!("0. Salir");

        match crud::leer_texto("Seleccione un módulo: ").as_str() {
            "1" => crud::menu_usuarios(&mut client),
            "2" => crud::menu_categorias(&mut client),
            "3" => crud::menu_productos(&mut client),
            "4" => crud::menu_ventas(&mut client),
            "0" => {
                println!("Saliendo del sistema...");
                break;
            }
            _ => println!("Opción no válida."),
        }
    }
}
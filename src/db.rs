use postgres::{Client, Error, NoTls};

pub fn conectar() -> Result<Client, Error> {
    let url = "host=localhost user=postgres password=8090 dbname=inventario_rust_db";
    Client::connect(url, NoTls)
}

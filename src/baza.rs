use rusqlite::Connection;

pub fn baza_ac_yol(yol: &str) -> Result<Connection, rusqlite::Error> {
    Connection::open(yol)
}
pub fn baza_hazirla(yol: &str) {
    let baza = match baza_ac_yol(yol) {
        Ok(b) => b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return;
        }
    };
    if let Err(e) = baza.execute(
        "CREATE TABLE IF NOT EXISTS mehsullar (
                id INTEGER PRIMARY KEY,
                ad TEXT NOT NULL,
                qiymet REAL NOT NULL
        )",
        (),
    ) {
        println!("SQL xetasi: {e}");
    }
}

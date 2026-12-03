use axum::{routing::get, Router};
use axum::response::Html;
use axum::extract::Path;
use axum::Json;
use rusqlite::Connection;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct Mehsul{
    ad: String,
    qiymet: f64,
}
async fn ana_sehife() -> Html<&'static str> {
    Html("<h1>=-=Mehsul Sayti=-=</h1><p>---Xos Geldiniz!---<p/>")
}
async fn salam() ->&'static str{
    "Salam Hormetli Yadigar Bey"
}
async fn salam_ad(Path(ad): Path<String>) ->String{
    format!("Salam {}", ad)
}
async fn mehsullar() ->Json<Vec<Mehsul>>{
    let mut siyahi: Vec<Mehsul> = Vec::new();

    let baza = match Connection::open("mehsullar.db") {
        Ok(b) =>b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return Json(siyahi);
        }
    };
    let mut sorgu = match baza.prepare("SELECT ad, qiymet FROM mehsullar") {
        Ok(s) => s,
        Err(e) =>{
            println!("SQL xetasi: {e}");
            return Json(siyahi);
        }
    };
    let neticeler = sorgu.query_map((), |setir| {
        Ok(Mehsul{
            ad: setir.get(0)?,
            qiymet: setir.get(1)?,
        })
    });
    match neticeler {
        Ok(siralar) =>{
            for sira in siralar {
                match sira {
                    Ok(m) =>siyahi.push(m),
                    Err(e) =>println!("Setir xetasi: {e}"),
                }
            }
        }
        Err(e) =>println!("SQL xetasi: {e}"),
    }
    Json(siyahi)
}
async fn mehsul_elave(Json(m): Json<Mehsul>) ->String {
    let baza = match Connection::open("mehsullar.db") {
        Ok(b) =>b,
        Err(e) => return format!("Baza xetasi: {e}"),
    };
    let netice = baza.execute(
        "INSERT INTO mehsullar (ad, qiymet) VALUES (?1, ?2)",
        (&m.ad, m.qiymet),
    );
    match netice {
        Ok(_) =>format!("Elave olundu: {} - {} AZN", m.ad, m.qiymet),
        Err(e) => return format!("SQL xetasi: {e}"),
    }
}
fn baza_hazirla() {
    let baza = match Connection::open("mehsullar.db") {
        Ok(b) =>b,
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
#[tokio::main] 
async fn main() {
        baza_hazirla();
    
    let app = Router::new()
        .route("/", get(ana_sehife))
        .route("/salam", get(salam))
        .route("/salam/{ad}", get(salam_ad))
        .route("/mehsullar", get(mehsullar).post(mehsul_elave));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
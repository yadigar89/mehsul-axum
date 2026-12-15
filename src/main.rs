mod yardimci;

use yardimci::html_temizle;
use axum::{routing::{get, post}, Router};
use axum::response::Html;
use axum::extract::Path;
use axum::extract::State;
use axum::Json;
use rusqlite::Connection;
use serde::{Serialize, Deserialize};
use axum::http::StatusCode;
use axum::Form;
use axum::response::Redirect;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Veziyyet{
    baza_yolu: String,
    sayac: Arc<Mutex<u32>>,
}
#[derive(Serialize, Deserialize)]
struct Mehsul{
    ad: String,
    qiymet: f64,
}
async fn ana_sehife() ->Html<&'static str> {
    Html("<h1>Mehsul Sayti</h1><p>Xos Gelmisen</p>")
}
async fn salam() ->&'static str {
    "Salam Yadigar Bey"
}
async fn salam_ad(Path(ad): Path<String>) ->String {
    format!("Salam {} necesen", ad)
}
async fn mehsullar(State(v): State<Veziyyet>)->Json<Vec<Mehsul>> {
    let mut siyahi: Vec<Mehsul> = Vec::new();

    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return Json(siyahi);
        }
    };
    let mut sorgu = match baza.prepare("SELECT ad, qiymet FROM mehsullar") {
        Ok(s) =>s,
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
                    Ok(m) => siyahi.push(m),
                    Err(e) => println!("Setir xetasi: {e}"),
                }
            }
        }
        Err(e) => println!("SQL xetasi: {e}"),
    }
    Json(siyahi)
}
async fn mehsul_elave(State(v): State<Veziyyet>,Json(m): Json<Mehsul>) ->(StatusCode,String) {
    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, format!("Baza xetasi: {e}")),
    };
    let netice = baza.execute(
        "INSERT INTO mehsullar (ad, qiymet) VALUES (?1, ?2)",
        (&m.ad, m.qiymet),
    );
    match netice {
        Ok(_) =>(
            StatusCode::CREATED,
            format!("Ealve olundu: {} - {} AZN",m.ad, m.qiymet)
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("SQL xetasi: {e}"),
        ),
    }
}
async fn mehsul_tek(State(v): State<Veziyyet>,
Path(id): Path<i64>) ->Result<Json<Mehsul>, StatusCode>{
    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) =>{
            println!("Baza xetasi: {e}");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let netice = baza.query_row(
        "SELECT ad, qiymet FROM mehsullar WHERE id = ?1",
        (id,),
        |setir| {
            Ok(Mehsul {
                ad: setir.get(0)?,
                qiymet: setir.get(1)?,
            })
        },
    );
    match netice {
        Ok(m) =>Ok(Json(m)),
        Err(rusqlite::Error::QueryReturnedNoRows) =>Err(StatusCode::NOT_FOUND),
        Err(e) =>{
            println!("SQL xetasi: {e}");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}
async fn mehsul_sil(State(v): State<Veziyyet>,Path(id): Path<i64>) ->StatusCode {
    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    };
    let netice = baza.execute("DELETE FROM mehsullar WHERE id = ?1", (id,));
    match netice {
        Ok(0) => StatusCode::NO_CONTENT,
        Ok(_) => StatusCode::NOT_FOUND,
        Err(e) => {
            println!("SQL xetasi: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
async fn sehife(State(v): State<Veziyyet>) ->Html<String> {
    let mut html = String::from("<h1>Mehsullar</h1><ul>");

    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) =>{
            println!("Baza xetasi: {e}");
            return Html(String::from("<p>Baza xetasi</p>"));
        }
    };
    let mut sorgu = match baza.prepare("SELECT id, ad, qiymet FROM mehsullar") {
        Ok(s) =>s,
        Err(e) => {
            println!("SQL xetasi: {e}");
            return Html(String::from("<p>SQL xetasi</p>"));
        }
    };
    let neticeler = sorgu.query_map((), |setir| {
        let id: i64 = setir.get(0)?;
        let ad: String = setir.get(1)?;
        let qiymet: f64 = setir.get(2)?;
        Ok((id, ad, qiymet))
    });
    match neticeler {
        Ok(siralar) =>{
            for sira in siralar {
                match sira {
                    Ok((id, ad, qiymet)) =>html.push_str(&format!(
                        r#"<li>{} - {} AZN<form method="post" action="/sil/{}" style="display:inline"><button>Sil</button></form></li>"#,
                        html_temizle(&ad),
                        qiymet,
                        id
                    )),
                    Err(e) =>println!("Setir xetasi: {e}"),
                }
            }
        }
        Err(e) =>println!("SQL xetasi: {e}"),
    }
        html.push_str("</ul>");
    html.push_str(r#"<h2>Yeni məhsul</h2><form method="post" action="/elave"><input name="ad" placeholder="Ad"><input name="qiymet" placeholder="Qiymət"><button>Əlavə et</button></form>"#);
    let mut d = v.sayac.lock().unwrap();
    *d += 1;
    html.push_str(&format!("<p>Sehife {} defe acilib</p>", *d));
    Html(html)
}
async fn forma_elave(State(v): State<Veziyyet>,Form(m): Form<Mehsul>)-> Result<Redirect, StatusCode>{
    if m.ad.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if m.qiymet < 0.0 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let baza = match baza_ac_yol(&v.baza_yolu){
        Ok(b) =>b,
        Err(e) =>{
            println!("Baza xetasi: {e}");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let netice = baza.execute(
        "INSERT INTO mehsullar (ad, qiymet) VALUES (?1, ?2)",
        (&m.ad, m.qiymet),
    );
    match netice{
        Ok(_) =>Ok(Redirect::to("/sehife")),
        Err(e) =>{
            println!("SQL xetasi: {e}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
async fn forma_sil(State(v): State<Veziyyet>,Path(id): Path<i64>) ->Result<Redirect, StatusCode>{
    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    match baza.execute("DELETE FROM mehsullar WHERE id = ?1",(id,)) {
        Ok(_) =>Ok(Redirect::to("/sehife")),
        Err(e) =>{
            println!("SQL xetasi: {e}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
fn baza_hazirla(yol: &str) {
    let baza = match baza_ac_yol(yol) {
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
                qiymet NOT NULL
        )",
        (),
    ) {
        println!("SQL xetasi: {e}")
    }
}
fn baza_ac_yol(yol: &str) ->Result<Connection, rusqlite::Error> {
    Connection::open(yol)
}
#[tokio::main]
async fn main() {

    let v = Veziyyet {
        baza_yolu: String::from("mehsullar.db"),
        sayac: Arc::new(Mutex::new(0)),
    };
    baza_hazirla(&v.baza_yolu);

    let app = Router::new()
        .route("/", get(ana_sehife))
        .route("/salam", get(salam))
        .route("/salam/{ad}", get(salam_ad))
        .route("/mehsullar", get(mehsullar).post(mehsul_elave))
        .route("/mehsullar/{id}", get(mehsul_tek).delete(mehsul_sil))
        .route("/sehife", get(sehife))
        .route("/elave", post(forma_elave))
        .route("/sil/{id}", post(forma_sil))
        .with_state(v);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3000").await {
        Ok(l) =>l,
        Err(e) => {
            println!("Server baslamadi(3000 qapisi): {e}");
            return;
        }
    };
    if let Err(e) = axum::serve(listener, app).await {
        println!("Server xetasi: {e}");
    }
}
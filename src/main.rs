mod yardimci;
mod baza;
mod mehsul;
mod vezyyet;
mod handlerler;

use handlerler::{
    forma_elave, forma_sil, mehsul_elave, mehsul_sil, mehsul_tek, mehsullar, sehife,
};
use vezyyet::Veziyyet;
use baza::baza_hazirla;
use axum::{routing::{get, post}, Router};
use axum::response::Html;
use axum::extract::Path;
use std::sync::{Arc, Mutex};



async fn ana_sehife() ->Html<&'static str> {
    Html("<h1>Mehsul Sayti</h1><p>Xos Gelmisen</p>")
}
async fn salam() ->&'static str {
    "Salam Yadigar Bey"
}
async fn salam_ad(Path(ad): Path<String>) ->String {
    format!("Salam {} necesen", ad)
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
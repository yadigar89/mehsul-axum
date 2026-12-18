mod baza;
mod handlerler;
mod mehsul;
mod vezyyet;
mod yardimci;

use axum::{
    Router,
    routing::{get, post},
};
use baza::baza_hazirla;
use handlerler::{
    ana_sehife, forma_elave, forma_sil, mehsul_elave, mehsul_sil, mehsul_tek, mehsullar, salam,
    salam_ad, sehife,
};
use std::sync::{Arc, Mutex};
use vezyyet::Veziyyet;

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
        Ok(l) => l,
        Err(e) => {
            println!("Server baslamadi(3000 qapisi): {e}");
            return;
        }
    };
    if let Err(e) = axum::serve(listener, app).await {
        println!("Server xetasi: {e}");
    }
}

use axum::{extract::State, response::Html};

use crate::baza::baza_ac_yol;
use crate::vezyyet::Veziyyet;
use crate::yardimci::html_temizle;

pub async fn sehife(State(v): State<Veziyyet>) ->Html<String> {
    let mut html = String::from("<h1>Mehsullar</h1><ul>");

    let baza = match baza_ac_yol(&v.baza_yolu) {
        Ok(b) =>b,
        Err(e) => {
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
                        r#"<li>{} - {} AZN<from method="post" action="/sil/{}" style="display:inline"><button>Sil</button></from></li>"#,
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
    html.push_str(r#"<h2>Yeni mehsul</h2><from method="post" action="/elave">
    <input name ="ad" placeholder="Ad"><input name="qiymet" placeholder="Qiymet">
    <button>Elave et</button></from>"#);
    let mut d = v.sayac.lock().unwrap();
    *d +=1;
    html.push_str(&format!("<p>Sehife {} defe acilib</p>", *d));
    Html(html)
}
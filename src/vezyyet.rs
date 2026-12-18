use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Veziyyet {
    pub baza_yolu: String,
    pub sayac: Arc<Mutex<u32>>,
}

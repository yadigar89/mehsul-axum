use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Mehsul {
    pub ad: String,
    pub qiymet: f64,
}

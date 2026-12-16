use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Mehsul {
    pub ad: String,
    pub qiymet: f64,
}
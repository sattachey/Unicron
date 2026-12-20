use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    pub os: String,
    pub address: String,
    pub status: bool,
}
use reqwest;
use tokio;


use serde::{Deserialize, Serialize};
use log::log;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aircraft {
    pub hex: String,
    #[serde(rename = "type")]
    pub message_type: String,

    pub flight: Option<String>,
    pub r: Option<String>,
    pub t: Option<String>,
    pub desc: Option<String>,

    pub alt_baro: Option<BarometricAltitude>,
    pub gs: Option<f64>,
    pub true_heading: Option<f64>,
    pub track: Option<f64>,

    pub squawk: Option<String>,
    pub emergency: Option<String>,
    pub category: Option<String>,

    pub lat: Option<f64>,
    pub lon: Option<f64>,

    pub nic: Option<u8>,
    pub rc: Option<u16>,
    pub seen_pos: Option<f64>,
    pub version: Option<u8>,
    pub nac_p: Option<u8>,
    pub nac_v: Option<u8>,
    pub sil: Option<u8>,
    pub sil_type: Option<String>,
    pub sda: Option<u8>,

    pub alert: Option<u8>,
    pub spi: Option<u8>,

    pub mlat: Option<Vec<String>>,
    pub tisb: Option<Vec<String>>,

    pub messages: Option<u64>,
    pub seen: Option<f64>,
    pub rssi: Option<f64>,

    pub dst: Option<f64>,
    pub dir: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AircraftResponse {
    pub ac: Option<Vec<Aircraft>>,
    pub msg: Option<String>,
    pub now: Option<u64>,
    pub total: Option<u64>,
    pub ctime: Option<u64>,
    pub ptime: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BarometricAltitude {
    Altitude(f64),
    Ground(String),
}


pub async fn get_aircraft_positions(latitude: f64, longitude: f64, range: u64) -> Option<Vec<Aircraft>> {
    match reqwest::get(
        format!("https://opendata.adsb.fi/api/v3/lat/{}/lon/{}/dist/{}",
                latitude,
                longitude,
                range)
    ).await {
        Ok(response) => {
            let json_result = response.json::<AircraftResponse>().await;
            match json_result {
                Ok(json) => Some(json.ac.unwrap_or(Vec::new())),
                Err(error) => {
                    logging::error(&error.to_string());
                    None
                },
            }
        }
        Err(error) => {
            logging::error(&error.to_string());
            None
        }
    }
}


#[cfg(test)]
mod tests {
    use reqwest::Response;
    use super::*;

    #[tokio::test]
    async fn test_deserialize() {
        let response = get_aircraft_positions(60.3179, 24.9496, 50).await;

        assert!(response.is_some());
        println!("{:?}", response);
    }
}
use crate::error::ZapError;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::str::FromStr;

pub struct ZapRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<String>,
    pub body: Option<String>,
}

impl ZapRequest {
    pub fn send(self) -> Result<reqwest::blocking::Response, ZapError> {
        let client = Client::new();

        // Konversi text method jadi tipe reqwest::Method
        let method = reqwest::Method::from_str(&self.method.to_uppercase())
            .map_err(|_| ZapError::InvalidMethod(self.method.clone()))?;

        // Parsing text headers ("Key : Value") jadi reqwest HeaderMap
        let mut header_map = HeaderMap::new();
        for h in self.headers {
            let parts: Vec<&str> = h.splitn(2, ':').collect();
            if parts.len() != 2 {
                return Err(ZapError::InvalidHeader(h));
            }

            let key = HeaderName::from_str(parts[0].trim())
                .map_err(|_| ZapError::InvalidHeader(h.clone()))?;

            let val = HeaderValue::from_str(parts[1].trim())
                .map_err(|_| ZapError::InvalidHeader(h.clone()))?;

            header_map.insert(key, val);
        }

        // Rakit request
        let mut req_builder = client.request(method, &self.url).headers(header_map);

        // Tambahkan body kalau user masukom flag -d
        if let Some(body_content) = self.body {
            req_builder = req_builder.body(body_content);
        }

        // Kirim request secara blocking
        let response = req_builder.send()?;
        Ok(response)
    }
}

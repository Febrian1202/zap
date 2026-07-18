use crate::cli::HttpMethod;
use crate::env::substitue_variables;
use crate::error::ZapError;
use crate::storage::Environment;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::str::FromStr;

pub struct ZapRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<String>,
    pub body: Option<String>,
}

impl ZapRequest {
    pub fn send(
        self,
        active_env: Option<&Environment>,
    ) -> Result<reqwest::blocking::Response, ZapError> {
        let client = Client::new();

        let method = match self.method {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Delete => reqwest::Method::DELETE,
            HttpMethod::Patch => reqwest::Method::PATCH,
            HttpMethod::Head => reqwest::Method::HEAD,
            HttpMethod::Options => reqwest::Method::OPTIONS,
        };

        // Substitusi URL
        let resolved_url = substitue_variables(&self.url, active_env);

        // Parsing text headers ("Key : Value") jadi reqwest HeaderMap
        let mut header_map = HeaderMap::new();
        for h in self.headers {
            // Substitusi header dulu sebelum di-split
            let resolved_h = substitue_variables(&h, active_env);

            let parts: Vec<&str> = resolved_h.splitn(2, ':').collect();
            if parts.len() != 2 {
                return Err(ZapError::InvalidHeader(h));
            }

            let key = HeaderName::from_str(parts[0].trim())
                .map_err(|_| ZapError::InvalidHeader(h.clone()))?;

            let val = HeaderValue::from_str(parts[1].trim())
                .map_err(|_| ZapError::InvalidHeader(h.clone()))?;

            header_map.insert(key, val);
        }

        // Subtitusi Body (kalau ada)
        let resolved_body = self.body.map(|b| substitue_variables(&b, active_env));

        // Rakit request
        let mut req_builder = client.request(method, &resolved_url).headers(header_map);

        // Tambahkan body kalau user masukom flag -d
        if let Some(body_content) = resolved_body {
            req_builder = req_builder.body(body_content);
        }

        // Kirim request secara blocking
        let response = req_builder.send()?;
        Ok(response)
    }
}

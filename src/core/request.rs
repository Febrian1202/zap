use crate::cli::HttpMethod;
use crate::core::env::substitute_variables;
use crate::core::error::ZapError;
use crate::core::response::ZapResponse;
use crate::core::storage::Environment;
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
    pub fn send(self, active_env: Option<&Environment>) -> Result<ZapResponse, ZapError> {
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
        let resolved_url = substitute_variables(&self.url, active_env);

        // Parsing text headers ("Key : Value") jadi reqwest HeaderMap
        let mut header_map = HeaderMap::new();
        for h in self.headers {
            // Substitusi header dulu sebelum di-split
            let resolved_h = substitute_variables(&h, active_env);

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
        let resolved_body = self.body.map(|b| substitute_variables(&b, active_env));

        // Rakit request
        let mut req_builder = client.request(method, &resolved_url).headers(header_map);

        // Tambahkan body kalau user masukom flag -d
        if let Some(body_content) = resolved_body {
            req_builder = req_builder.body(body_content);
        }

        // Kirim request secara blocking
        let reqwest_response = req_builder.send()?;

        let zap_response = ZapResponse::from_reqwest(reqwest_response);
        Ok(zap_response)
    }
}

// Unit test untuk request.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::HttpMethod;

    // Test ini akan benar-benar nge-hit internet.
    // Kita pakaikan atribut #[ignore] supaya tidak berjalan otomatis pas `cargo test`,
    // tapi bisa dijalankan manual pakai `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn test_actual_http_request_success() {
        let req = ZapRequest {
            method: HttpMethod::Get,
            url: "https://jsonplaceholder.typicode.com/todos/1".to_string(),
            headers: vec!["Accept: application/json".to_string()],
            body: None,
        };

        // Pastikan tidak ada environment (None)
        let response = req.send(None);

        // Cek bahwa response-nya Ok (berhasil)
        assert!(response.is_ok());

        // Ekstrak response-nya dan cek status code 200
        let res = response.unwrap();
        assert_eq!(res.status, "200 OK");
    }

    // Test untuk memastikan ZapError keluar saat format header salah ketik
    #[test]
    fn test_invalid_header_format() {
        let req = ZapRequest {
            method: HttpMethod::Get,
            url: "https://httpbin.org/get".to_string(),
            // Format header salah, tidak ada titik dua (:)
            headers: vec!["Accept application/json".to_string()],
            body: None,
        };

        // Karena header salah, fungsi send seharusnya return Err() SEBELUM ngirim request
        let response = req.send(None);

        // Harusnya mengembalikan Error
        assert!(response.is_err());
    }
}

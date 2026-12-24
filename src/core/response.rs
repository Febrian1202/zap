use crate::core::error::ZapError;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ZapResponse {
    pub status: String,
    pub headers: HashMap<String, String>,
    pub body: String,
    /// Waktu dari mulai kirim sampai body selesai dibaca.
    pub duration: Duration,
}

impl ZapResponse {
    /// Baca response sampai body-nya habis. `started` adalah saat request mulai dikirim.
    pub fn from_reqwest(
        response: reqwest::blocking::Response,
        started: Instant,
    ) -> Result<Self, ZapError> {
        let status = response.status().to_string();

        let mut headers = HashMap::new();
        for (key, value) in response.headers() {
            headers.insert(
                key.to_string(),
                value.to_str().unwrap_or("[unprintable]").to_string(),
            );
        }

        // Cek JSON dan format
        let is_json = headers
            .get("content-type")
            .is_some_and(|v| v.contains("application/json"));

        let raw_text = response.text().map_err(ZapError::ReadBody)?;
        let duration = started.elapsed();

        let body = if is_json
            && let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&raw_text)
            && let Ok(pretty) = serde_json::to_string_pretty(&json_val)
        {
            pretty
        } else {
            raw_text
        };

        Ok(Self {
            status,
            headers,
            body,
            duration,
        })
    }
}

pub fn print_response(response: ZapResponse) {
    println!("Status: {}", response.status);
    println!("Durasi: {} ms", response.duration.as_millis());
    println!("\n--- Headers ---");

    for (key, value) in response.headers {
        println!("{}: {}", key, value);
    }

    println!("\n--- Body ---");

    println!("{}", response.body);
}

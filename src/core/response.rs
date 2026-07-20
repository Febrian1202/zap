use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ZapResponse {
    pub status: String,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub duration: u64,
}

impl ZapResponse {
    // Fungsi untuk mengubah reqwest response menjadi ZapResponse
    pub fn from_reqwest(response: reqwest::blocking::Response) -> Self {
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

        let raw_text = response
            .text()
            .unwrap_or_else(|_| "[Failed to read body".to_string());

        let body = if is_json
            && let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&raw_text)
            && let Ok(pretty) = serde_json::to_string_pretty(&json_val)
        {
            pretty
        } else {
            raw_text
        };

        Self {
            status,
            headers,
            body,
            duration: 0,
        }
    }
}

pub fn print_response(response: ZapResponse) {
    println!("Status: {}", response.status);
    println!("\n--- Headers ---");

    for (key, value) in response.headers {
        println!("{}: {}", key, value);
    }

    println!("\n--- Body ---");

    println!("{}", response.body);
}

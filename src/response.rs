use reqwest::blocking::Response;
use serde_json::Value;

pub fn print_response(response: Response) {
    println!("Status: {}", response.status());
    println!("\n--- Headers ---");

    for (key, value) in response.headers() {
        println!(
            "{}: {}",
            key.as_str(),
            value.to_str().unwrap_or("[unprintable]")
        );
    }

    println!("\n--- Body ---");

    // Cek apakah response berupa JSON
    let is_json = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map_or(false, |v| v.contains("application/json"));

    // Ambil body sebagai string
    let text = response
        .text()
        .unwrap_or_else(|_| "[Failed to read body".to_string());

    if is_json {
        // Coba parse text JSON
        if let Ok(json_val) = serde_json::from_str::<Value>(&text) {
            if let Ok(pretty) = serde_json::to_string_pretty(&json_val) {
                println!("{}", pretty);
                return;
            }
        }
    }

    println!("{}", text)
}

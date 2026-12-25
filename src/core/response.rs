use crate::core::error::ZapError;
use reqwest::header::CONTENT_TYPE;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ZapResponse {
    pub status: String,
    // Daftar, bukan map, karena nama seperti Set-Cookie boleh muncul lebih dari sekali.
    pub headers: Vec<(String, String)>,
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

        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.to_string(),
                    value.to_str().unwrap_or("[unprintable]").to_string(),
                )
            })
            .collect();

        // Cek JSON dan format
        let is_json = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.contains("application/json"));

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

    /// Semua header sebagai teks, satu baris `nama: nilai` untuk tiap header.
    pub fn header_text(&self) -> String {
        self.headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn print_response(response: ZapResponse) {
    println!("Status: {}", response.status);
    println!("Durasi: {} ms", response.duration.as_millis());
    println!("\n--- Headers ---");
    println!("{}", response.header_text());

    println!("\n--- Body ---");

    println!("{}", response.body);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn receive(raw: &'static str) -> Result<ZapResponse, ZapError> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]).unwrap();
            stream.write_all(raw.as_bytes()).unwrap();
        });
        let started = Instant::now();
        let response = reqwest::blocking::get(url).unwrap();
        server.join().unwrap();
        ZapResponse::from_reqwest(response, started)
    }

    #[test]
    fn repeated_headers_are_all_kept() {
        let response = receive(
            "HTTP/1.1 200 OK\r\nSet-Cookie: sesi=a81f\r\nContent-Length: 2\r\n\
             Set-Cookie: tema=gelap\r\n\r\nok",
        )
        .unwrap();

        let text = response.header_text();
        let cookies: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("set-cookie"))
            .collect();
        assert_eq!(cookies, ["set-cookie: sesi=a81f", "set-cookie: tema=gelap"]);
        assert!(text.lines().any(|line| line == "content-length: 2"));
    }

    #[test]
    fn json_body_is_formatted() {
        let response = receive(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 7\r\n\r\n{\"a\":1}",
        )
        .unwrap();

        assert_eq!(response.body, "{\n  \"a\": 1\n}");
    }

    #[test]
    fn cut_off_body_is_an_error() {
        let result = receive("HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc");

        assert!(matches!(result, Err(ZapError::ReadBody(_))));
    }
}

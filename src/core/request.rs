use crate::core::env::substitute_variables;
use crate::core::error::ZapError;
use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, QueryParam, SavedRequest};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::str::FromStr;
use std::time::Instant;

/// Method HTTP yang didukung Zap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
}

impl HttpMethod {
    /// Semua method yang didukung, sesuai urutan tampilnya.
    pub const ALL: [Self; 7] = [
        Self::Get,
        Self::Post,
        Self::Put,
        Self::Patch,
        Self::Delete,
        Self::Head,
        Self::Options,
    ];

    /// Nama method seperti yang disimpan di file koleksi, misalnya `GET`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

impl From<HttpMethod> for reqwest::Method {
    fn from(method: HttpMethod) -> Self {
        match method {
            HttpMethod::Get => Self::GET,
            HttpMethod::Post => Self::POST,
            HttpMethod::Put => Self::PUT,
            HttpMethod::Delete => Self::DELETE,
            HttpMethod::Patch => Self::PATCH,
            HttpMethod::Head => Self::HEAD,
            HttpMethod::Options => Self::OPTIONS,
        }
    }
}

impl FromStr for HttpMethod {
    type Err = ZapError;

    /// Baca nama method tanpa membedakan huruf besar dan kecil.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|method| method.as_str().eq_ignore_ascii_case(name))
            .ok_or_else(|| ZapError::UnknownMethod(name.to_string()))
    }
}

#[derive(Debug)]
pub struct ZapRequest {
    pub method: HttpMethod,
    pub url: String,
    pub query: Vec<QueryParam>,
    pub headers: Vec<String>,
    pub body: Option<String>,
}

impl TryFrom<&SavedRequest> for ZapRequest {
    type Error = ZapError;

    /// Siapkan request tersimpan untuk dikirim. Gagal kalau method-nya tidak dikenal.
    fn try_from(saved: &SavedRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            method: saved.method.parse()?,
            url: saved.url.clone(),
            query: saved.query.clone(),
            headers: saved.headers.clone(),
            body: saved.body.clone(),
        })
    }
}

impl ZapRequest {
    pub fn send(self, active_env: Option<&Environment>) -> Result<ZapResponse, ZapError> {
        let client = Client::new();

        // Substitusi URL
        let mut resolved_url = parse_url(&substitute_variables(&self.url, active_env)?)?;

        for param in self.query {
            if param.name.trim().is_empty() {
                if param.value.is_empty() {
                    continue;
                }
                return Err(ZapError::MissingName {
                    part: "Query",
                    value: param.value,
                });
            }
            let name = substitute_variables(&param.name, active_env)?;
            let value = substitute_variables(&param.value, active_env)?;
            resolved_url.query_pairs_mut().append_pair(&name, &value);
        }

        // Parsing text headers ("Key : Value") jadi reqwest HeaderMap
        let mut header_map = HeaderMap::new();
        for h in self.headers {
            // Substitusi header dulu sebelum di-split
            let resolved_h = substitute_variables(&h, active_env)?;

            let Some((name, value)) = split_header(&resolved_h) else {
                return Err(ZapError::InvalidHeader(h));
            };
            if name.is_empty() {
                return Err(ZapError::MissingName {
                    part: "Header",
                    value: split_header(&h).map_or("", |(_, value)| value).to_string(),
                });
            }

            let key = HeaderName::from_str(name).map_err(|_| ZapError::InvalidHeader(h.clone()))?;
            let val =
                HeaderValue::from_str(value).map_err(|_| ZapError::InvalidHeader(h.clone()))?;

            // Nama yang sama boleh muncul lebih dari sekali.
            header_map.append(key, val);
        }

        // Subtitusi Body (kalau ada)
        let resolved_body = self
            .body
            .map(|b| substitute_variables(&b, active_env))
            .transpose()?
            .filter(|b| !b.is_empty());

        // Rakit request
        let mut req_builder = client
            .request(self.method.into(), resolved_url)
            .headers(header_map);

        // Tambahkan body kalau user masukom flag -d
        if let Some(body_content) = resolved_body {
            req_builder = req_builder.body(body_content);
        }

        // Kirim request secara blocking
        let started = Instant::now();
        ZapResponse::from_reqwest(req_builder.send()?, started)
    }
}

/// Pisahkan `Nama: Nilai`, tanpa spasi di tepinya.
pub fn split_header(header: &str) -> Option<(&str, &str)> {
    let (name, value) = header.split_once(':')?;
    Some((name.trim(), value.trim()))
}

fn parse_url(url: &str) -> Result<reqwest::Url, ZapError> {
    let url = url.trim();
    if url.is_empty() {
        return Err(ZapError::EmptyUrl);
    }

    // Tanpa cek ini, `localhost:3000` terbaca sebagai URL dengan skema `localhost`.
    let has_scheme = ["http://", "https://"].iter().any(|scheme| {
        url.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    });
    if !has_scheme {
        return Err(ZapError::InvalidUrl(
            "harus diawali http:// atau https://".to_string(),
        ));
    }

    reqwest::Url::parse(url).map_err(|e| ZapError::InvalidUrl(e.to_string()))
}

// Unit test untuk request.rs
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Duration;

    // Test ini akan benar-benar nge-hit internet.
    // Kita pakaikan atribut #[ignore] supaya tidak berjalan otomatis pas `cargo test`,
    // tapi bisa dijalankan manual pakai `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn test_actual_http_request_success() {
        let req = ZapRequest {
            method: HttpMethod::Get,
            url: "https://jsonplaceholder.typicode.com/todos/1".to_string(),
            query: vec![],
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
            query: vec![],
            // Format header salah, tidak ada titik dua (:)
            headers: vec!["Accept application/json".to_string()],
            body: None,
        };

        // Karena header salah, fungsi send seharusnya return Err() SEBELUM ngirim request
        let response = req.send(None);

        // Harusnya mengembalikan Error
        assert!(response.is_err());
    }

    fn saved_with_method(method: &str) -> SavedRequest {
        SavedRequest {
            method: method.to_string(),
            url: "http://example.test/".to_string(),
            query: vec![],
            headers: vec!["Accept: */*".to_string()],
            body: Some("isi".to_string()),
        }
    }

    #[test]
    fn saved_request_converts_for_every_supported_method() {
        for (name, expected) in [
            ("GET", HttpMethod::Get),
            ("POST", HttpMethod::Post),
            ("PUT", HttpMethod::Put),
            ("DELETE", HttpMethod::Delete),
            ("PATCH", HttpMethod::Patch),
            ("HEAD", HttpMethod::Head),
            ("OPTIONS", HttpMethod::Options),
            ("get", HttpMethod::Get),
        ] {
            let request = ZapRequest::try_from(&saved_with_method(name)).unwrap();

            assert_eq!(request.method, expected);
            assert_eq!(request.url, "http://example.test/");
            assert_eq!(request.headers, ["Accept: */*"]);
            assert_eq!(request.body.as_deref(), Some("isi"));
        }
    }

    #[test]
    fn saved_request_with_unknown_method_is_an_error() {
        let error = ZapRequest::try_from(&saved_with_method("TRACE")).unwrap_err();

        assert!(matches!(&error, ZapError::UnknownMethod(name) if name == "TRACE"));
        assert!(error.to_string().contains("TRACE"), "{error}");
    }

    #[test]
    fn every_method_keeps_its_name_when_saved_and_sent() {
        for method in HttpMethod::ALL {
            assert_eq!(method.as_str().parse::<HttpMethod>().unwrap(), method);
            assert_eq!(reqwest::Method::from(method).as_str(), method.as_str());
        }
    }

    /// Server lokal untuk satu request: kirim `head`, tunggu `pause`, lalu kirim `rest`.
    fn serve_once(head: &'static str, pause: Duration, rest: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            stream.write_all(head.as_bytes()).unwrap();
            thread::sleep(pause);
            stream.write_all(rest.as_bytes()).unwrap();
        });
        url
    }

    fn get(url: &str) -> ZapRequest {
        ZapRequest {
            method: HttpMethod::Get,
            url: url.to_string(),
            query: vec![],
            headers: vec![],
            body: None,
        }
    }

    #[test]
    fn duration_includes_reading_the_body() {
        let pause = Duration::from_millis(150);
        let url = serve_once(
            "HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nha",
            pause,
            "lo",
        );

        let response = get(&url).send(None).unwrap();

        assert_eq!(response.body, "halo");
        assert!(response.duration >= pause, "{:?}", response.duration);
    }

    #[test]
    fn body_that_ends_too_early_is_an_error() {
        let url = serve_once(
            "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nha",
            Duration::ZERO,
            "",
        );

        let error = get(&url).send(None).unwrap_err();

        assert!(matches!(error, ZapError::ReadBody(_)), "{error}");
    }

    #[test]
    fn empty_url_is_an_error() {
        for url in ["", "  "] {
            let error = get(url).send(None).unwrap_err();
            assert!(matches!(error, ZapError::EmptyUrl), "{error}");
        }
    }

    #[test]
    fn invalid_url_is_an_error_with_a_reason() {
        for (url, reason) in [
            ("example.test/api", "http://"),
            // `Url::parse` menganggap `localhost` di sini sebagai nama skema.
            ("localhost:3000/api", "http://"),
            ("ftp://example.test/", "http://"),
            ("http://", "host"),
            ("http://example.test:99999/", "port"),
        ] {
            let error = get(url).send(None).unwrap_err();
            assert!(matches!(error, ZapError::InvalidUrl(_)), "{url}: {error}");
            assert!(error.to_string().contains(reason), "{url}: {error}");
        }
    }

    #[test]
    fn unknown_variable_anywhere_stops_the_request() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let connected = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&connected);
        // Koneksi langsung ditutup, supaya kegagalan test ini tidak menunggu timeout.
        thread::spawn(move || {
            for _stream in listener.incoming() {
                seen.store(true, Ordering::SeqCst);
            }
        });

        let mut in_header = get(&url);
        in_header.headers = vec!["X-Trace: {{salah}}".to_string()];
        let mut in_body = get(&url);
        in_body.body = Some("{{salah}}".to_string());

        for request in [get(&format!("{url}{{{{salah}}}}")), in_header, in_body] {
            let error = request.send(None).unwrap_err();
            assert!(error.to_string().contains("{{salah}}"), "{error}");
        }

        assert!(!connected.load(Ordering::SeqCst), "request tetap dikirim");
    }

    /// Kirim request ke server lokal, lalu kembalikan teks mentah yang diterimanya.
    fn received(build: impl FnOnce(String) -> ZapRequest, env: Option<&Environment>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            let size = stream.read(&mut buffer).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
            String::from_utf8_lossy(&buffer[..size]).into_owned()
        });
        build(base).send(env).unwrap();
        server.join().unwrap()
    }

    fn param(name: &str, value: &str) -> QueryParam {
        QueryParam {
            name: name.to_string(),
            value: value.to_string(),
        }
    }

    #[test]
    fn query_is_encoded_and_joined_to_the_query_in_the_url() {
        let env = Environment {
            name: "dev".to_string(),
            vars: [("kata".to_string(), "a&b=c".to_string())].into(),
        };

        let text = received(
            |base| {
                let mut request = get(&format!("{base}/cari?asli=1#bagian"));
                request.query = vec![
                    param("q", "kopi susu"),
                    param("q", "{{kata}}"),
                    param("{{kata}}", "é"),
                    param("kosong", ""),
                    param("", ""),
                ];
                request
            },
            Some(&env),
        );

        assert_eq!(
            text.lines().next().unwrap(),
            "GET /cari?asli=1&q=kopi+susu&q=a%26b%3Dc&a%26b%3Dc=%C3%A9&kosong= HTTP/1.1"
        );
    }

    #[test]
    fn url_without_query_stays_the_same() {
        let text = received(|base| get(&format!("{base}/polos")), None);

        assert_eq!(text.lines().next().unwrap(), "GET /polos HTTP/1.1");
    }

    #[test]
    fn repeated_headers_are_all_sent() {
        let text = received(
            |base| {
                let mut request = get(&base);
                request.headers = vec!["X-Tag: satu".to_string(), "X-Tag: dua".to_string()];
                request
            },
            None,
        );

        let tags: Vec<_> = text
            .lines()
            .filter_map(|line| line.strip_prefix("x-tag: "))
            .collect();
        assert_eq!(tags, ["satu", "dua"]);
    }

    #[test]
    fn empty_body_is_sent_as_no_body() {
        let env = Environment {
            name: "dev".to_string(),
            vars: [("kosong".to_string(), String::new())].into(),
        };
        let send = |body: Option<&str>| {
            let text = received(
                |base| {
                    let mut request = get(&base);
                    request.body = body.map(str::to_string);
                    request
                },
                Some(&env),
            );
            text.to_ascii_lowercase()
        };

        for body in [None, Some(""), Some("{{kosong}}")] {
            let text = send(body);
            assert!(!text.contains("content-length"), "{body:?}: {text}");
        }
        assert!(send(Some("\n")).contains("content-length: 1"));
    }

    #[test]
    fn value_without_a_name_is_an_error() {
        let mut header = get("http://127.0.0.1:1/");
        header.headers = vec![": rahasia".to_string()];
        let mut query = get("http://127.0.0.1:1/");
        query.query = vec![param(" ", "rahasia")];

        for (request, part) in [(header, "Header"), (query, "Query")] {
            let error = request.send(None).unwrap_err();
            assert!(matches!(error, ZapError::MissingName { .. }), "{error}");
            assert!(error.to_string().starts_with(part), "{error}");
        }
    }

    #[test]
    fn header_is_split_at_the_first_colon() {
        assert_eq!(
            split_header("Referer : http://x/ "),
            Some(("Referer", "http://x/"))
        );
        assert_eq!(split_header("tanpa titik dua"), None);
    }
}

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::thread;
use tempfile::TempDir;

const CORRUPT: &str = r#"{"login": {"method": "GET", "url": "#;
const HISTORY: &str = r#"{"method":"GET","url":"http://example.test/","headers":[],"body":null}"#;

/// Folder data sementara. `HOME` ikut dialihkan supaya `~/.zap` asli tetap aman
/// walaupun dukungan `ZAP_HOME` suatu saat rusak.
struct Sandbox {
    home: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir(home.path().join("data")).unwrap();
        Self { home }
    }

    fn data(&self, file: &str) -> PathBuf {
        self.home.path().join("data").join(file)
    }

    fn isolate(&self, mut command: Command) -> Output {
        command
            .env("HOME", self.home.path())
            .env("ZAP_HOME", self.home.path().join("data"))
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn zap(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zap"));
        command.args(args);
        self.isolate(command)
    }
}

fn assert_fails_naming(output: &Output, file: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains(file), "stderr: {stderr}");
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
}

#[test]
fn saved_request_is_listed_from_zap_home() {
    let sandbox = Sandbox::new();
    fs::write(sandbox.data("history.json"), HISTORY).unwrap();

    let save = sandbox.zap(&["save", "login"]);
    assert!(save.status.success(), "{save:?}");
    assert!(sandbox.data("request.json").exists());

    let list = sandbox.zap(&["list"]);
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(
        stdout.contains("login: [GET] http://example.test/"),
        "{stdout}"
    );
}

#[test]
fn default_data_dir_is_dot_zap_in_home() {
    let sandbox = Sandbox::new();
    let dot_zap = sandbox.home.path().join(".zap");
    fs::create_dir(&dot_zap).unwrap();
    fs::write(dot_zap.join("history.json"), HISTORY).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_zap"))
        .args(["save", "login"])
        .env("HOME", sandbox.home.path())
        .env_remove("ZAP_HOME")
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert!(dot_zap.join("request.json").exists());
}

#[test]
fn list_without_collection_is_empty_not_an_error() {
    let output = Sandbox::new().zap(&["list"]);

    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("Belum ada request"));
}

#[test]
fn list_is_sorted_by_name() {
    let sandbox = Sandbox::new();
    let names = ["h", "c", "a", "g", "e", "b", "f", "d"];
    let entries = names.map(|name| format!(r#""{name}":{HISTORY}"#));
    fs::write(
        sandbox.data("request.json"),
        format!("{{{}}}", entries.join(",")),
    )
    .unwrap();

    let output = sandbox.zap(&["list"]);

    let stdout = String::from_utf8_lossy(&output.stdout);
    let listed: Vec<_> = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("- ")?.split(':').next())
        .collect();
    assert_eq!(listed, ["a", "b", "c", "d", "e", "f", "g", "h"]);
}

#[test]
fn save_leaves_corrupt_collection_untouched() {
    let sandbox = Sandbox::new();
    fs::write(sandbox.data("history.json"), HISTORY).unwrap();
    fs::write(sandbox.data("request.json"), CORRUPT).unwrap();

    let output = sandbox.zap(&["save", "login"]);

    assert_fails_naming(&output, "request.json");
    assert_eq!(
        fs::read_to_string(sandbox.data("request.json")).unwrap(),
        CORRUPT
    );
}

#[test]
fn cli_names_the_corrupt_file() {
    for (file, args) in [
        ("request.json", &["list"][..]),
        ("request.json", &["run", "login"][..]),
        ("history.json", &["save", "login"][..]),
        (
            "environment.json",
            &["req", "GET", "http://127.0.0.1:1/", "-e", "dev"][..],
        ),
    ] {
        let sandbox = Sandbox::new();
        fs::write(sandbox.data(file), CORRUPT).unwrap();

        assert_fails_naming(&sandbox.zap(args), file);
    }
}

#[test]
fn tui_names_the_corrupt_file_instead_of_opening() {
    for file in ["request.json", "environment.json"] {
        let sandbox = Sandbox::new();
        fs::write(sandbox.data(file), CORRUPT).unwrap();

        let output = sandbox.zap(&[]);

        assert_fails_naming(&output, file);
        // Tidak ada kode escape: layar TUI belum sempat dibuka.
        assert!(output.stdout.is_empty(), "{output:?}");
    }
}

#[test]
fn unknown_method_only_fails_the_request_that_uses_it() {
    let sandbox = Sandbox::new();
    let collection =
        r#"{"aneh":{"method":"TRACE","url":"http://127.0.0.1:1/","headers":[],"body":null}}"#;
    fs::write(sandbox.data("request.json"), collection).unwrap();

    assert_fails_naming(&sandbox.zap(&["run", "aneh"]), "TRACE");
    assert!(sandbox.zap(&["list"]).status.success());
}

/// Batas ukuran file dari `ulimit` membuat penulisan berhenti di tengah jalan,
/// sama seperti disk penuh.
#[cfg(unix)]
#[test]
fn write_that_fails_halfway_keeps_the_old_collection() {
    let sandbox = Sandbox::new();
    let old = format!(
        r#"{{"big":{{"method":"POST","url":"http://example.test/","headers":[],"body":"{}"}}}}"#,
        "x".repeat(8192)
    );
    fs::write(sandbox.data("history.json"), HISTORY).unwrap();
    fs::write(sandbox.data("request.json"), &old).unwrap();

    let mut command = Command::new("sh");
    command
        .args(["-c", r#"trap "" XFSZ; ulimit -f 1; exec "$0" save login"#])
        .arg(env!("CARGO_BIN_EXE_zap"));
    let output = sandbox.isolate(command);

    assert_fails_naming(&output, "request.json");
    assert_eq!(
        fs::read_to_string(sandbox.data("request.json")).unwrap(),
        old
    );
    let mut files: Vec<_> = fs::read_dir(sandbox.home.path().join("data"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(files, ["history.json", "request.json"]);
}

#[test]
fn run_sends_saved_auth_and_reports_the_ignored_header() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        [(); 2].map(|()| {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            let size = stream.read(&mut buffer).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
            String::from_utf8_lossy(&buffer[..size]).into_owned()
        })
    });
    let sandbox = Sandbox::new();
    let auth = r#""auth":{"type":"bearer","token":"{{token}}"}"#;
    let collection = format!(
        r#"{{"polos":{{"method":"GET","url":"{url}","headers":[],"body":null,{auth}}},
            "ganda":{{"method":"GET","url":"{url}","headers":["authorization: manual"],"body":null,{auth}}}}}"#
    );
    fs::write(sandbox.data("request.json"), collection).unwrap();
    let environment = r#"[{"name":"dev","vars":{"token":"abc"}}]"#;
    fs::write(sandbox.data("environment.json"), environment).unwrap();

    let plain = sandbox.zap(&["run", "polos", "-e", "dev"]);
    let double = sandbox.zap(&["run", "ganda", "-e", "dev"]);

    assert!(plain.status.success(), "{plain:?}");
    assert!(plain.stderr.is_empty(), "{plain:?}");
    assert!(double.status.success(), "{double:?}");
    let stderr = String::from_utf8_lossy(&double.stderr);
    assert!(
        stderr.contains("Header Authorization diabaikan"),
        "{stderr}"
    );
    for request in server.join().unwrap() {
        assert_eq!(request.matches("authorization: ").count(), 1, "{request}");
        assert!(
            request.contains("authorization: Bearer abc\r\n"),
            "{request}"
        );
    }
}

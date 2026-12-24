mod cli;
pub mod core;
pub mod ui;

use clap::Parser;
use cli::{Cli, Commands};
use core::request::ZapRequest;
use core::response;
use core::storage::{SavedRequest, Storage};
use std::process::{self, ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // Mengembalikan error dari main akan mencetak bentuk Debug-nya.
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Baca argumen dari CLI
    let args = Cli::parse();
    let storage = Storage::from_env()?;

    match args.command {
        Some(Commands::Request {
            method,
            url,
            headers,
            body,
            env,
        }) => {
            // Eksekusi Request seperti biasa
            let zap_req = ZapRequest {
                method: method.clone(),
                url: url.clone(),
                headers: headers.clone(),
                body: body.clone(),
            };

            // Simpan sejarah hanya jika formasi request-nya masuk akal
            let saved_format = SavedRequest {
                method: format!("{:?}", method).to_uppercase(),
                url,
                headers,
                body,
            };
            storage.save_last_request(&saved_format)?;

            let mut active_env = None;
            let loaded_envs = storage.load_environment()?;

            if let Some(env_name) = env {
                active_env = loaded_envs.iter().find(|e| e.name == env_name);

                if active_env.is_none() {
                    eprintln!(
                        "Environment '{}' tidak ditemukan di environment.json",
                        env_name
                    );
                    process::exit(1);
                }
            }

            // Eksekusi
            match zap_req.send(active_env) {
                Ok(res) => response::print_response(res),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }

        Some(Commands::Save { name }) => {
            if let Some(last) = storage.load_last_request()? {
                let mut collection = storage.load_collection()?;
                collection.insert(name.clone(), last);
                storage.save_collection(&collection)?;
                println!("Request berhasil disimpan dengan nama: '{}'", name)
            } else {
                eprintln!("Belum ada request yang pernah dijalankan.");
                process::exit(1);
            }
        }

        Some(Commands::List) => {
            let collection = storage.load_collection()?;
            if collection.is_empty() {
                println!("Belum ada request yang disimpan.");
            } else {
                println!("--- Saved Requests ---");
                for (name, req) in collection.iter() {
                    println!("- {}: [{}] {}", name, req.method, req.url);
                }
            }
        }

        Some(Commands::Run { name, env }) => {
            let collection = storage.load_collection()?;
            if let Some(saved) = collection.get(&name) {
                // Konversi format simpanan ke ZapRequest

                // Ubah text method di JSON kembali jadi Enum clap
                let enum_method = match saved.method.as_str() {
                    "GET" => cli::HttpMethod::Get,
                    "POST" => cli::HttpMethod::Post,
                    "PUT" => cli::HttpMethod::Put,
                    "DELETE" => cli::HttpMethod::Delete,
                    "OPTIONS" => cli::HttpMethod::Options,
                    "HEAD" => cli::HttpMethod::Head,
                    "PATCH" => cli::HttpMethod::Patch,
                    _ => {
                        eprintln!("Method tidak dikenali: {}", saved.method);
                        process::exit(1);
                    }
                };

                let zap_req = ZapRequest {
                    method: enum_method,
                    url: saved.url.clone(),
                    headers: saved.headers.clone(),
                    body: saved.body.clone(),
                };

                // Cari environment aktif
                let mut active_env = None;
                let loaded_envs = storage.load_environment()?;

                if let Some(env_name) = env {
                    active_env = loaded_envs.iter().find(|e| e.name == env_name);
                    if active_env.is_none() {
                        eprintln!(
                            "Environment '{}' tidak ditemukan di environment.json",
                            env_name
                        );
                        process::exit(1);
                    }
                }

                // Eksekusi
                match zap_req.send(active_env) {
                    Ok(res) => response::print_response(res),
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        process::exit(1);
                    }
                }
            } else {
                eprintln!("Request '{}' tidak ditemukan.", name);
                process::exit(1);
            }
        }
        None => {
            // Load koleksi request dari storage
            let collection = storage.load_collection()?;

            // Ubah HashMap menjadi Vec agar mudah diakses berdasarkan indeks
            let saved_requests: Vec<(String, SavedRequest)> = collection.into_iter().collect();

            // Load environment
            let environments = storage.load_environment()?;

            // Oper data ke UI
            ui::run_app(saved_requests, environments)?;
        }
    }

    Ok(())
}

mod cli;
mod error;
mod request;
mod response;
mod storage;

use clap::Parser;
use cli::{Cli, Commands};
use request::ZapRequest;
use std::process;

fn main() {
    // Baca argumen dari CLI
    let args = Cli::parse();

    match args.command {
        Commands::Request {
            method,
            url,
            headers,
            body,
        } => {
            // Eksekusi Request seperti biasa
            let zap_req = ZapRequest {
                method: method.clone(),
                url: url.clone(),
                headers: headers.clone(),
                body: body.clone(),
            };

            // Simpan sejarah hanya jika formasi request-nya masuk akal
            let saved_format = storage::SavedRequest {
                method: format!("{:?}", method).to_uppercase(),
                url,
                headers,
                body,
            };
            storage::save_last_request(&saved_format);

            // Eksekusi
            match zap_req.send() {
                Ok(res) => response::print_response(res),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }

        Commands::Save { name } => {
            if let Some(last) = storage::load_last_request() {
                let mut collection = storage::load_collection();
                collection.insert(name.clone(), last);
                storage::save_collection(&collection);
                println!("Request berhasil disimpan dengan nama: '{}'", name)
            } else {
                eprintln!("Belum ada request yang pernah dijalankan.");
                process::exit(1);
            }
        }

        Commands::List => {
            let collection = storage::load_collection();
            if collection.is_empty() {
                println!("Belum ada request yang disimpan.");
            } else {
                println!("--- Saved Requests ---");
                for (name, req) in collection.iter() {
                    println!("- {}: [{}] {}", name, req.method, req.url);
                }
            }
        }

        Commands::Run { name } => {
            let collection = storage::load_collection();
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

                // Eksekusi
                match zap_req.send() {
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
    }
}

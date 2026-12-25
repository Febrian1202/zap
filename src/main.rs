mod cli;
pub mod core;
pub mod ui;

use clap::Parser;
use cli::{Cli, Commands};
use core::error::ZapError;
use core::request::{ZapRequest, is_authorization, split_header};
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
            let saved = SavedRequest {
                method: method.as_str().to_string(),
                url,
                query: Vec::new(),
                headers,
                body,
                auth: None,
            };
            storage.save_last_request(&saved)?;

            send_and_print(&storage, &saved, env.as_deref())?;
        }

        Some(Commands::Save { name }) => {
            if let Some(last) = storage.load_last_request()? {
                storage.update_request(&name, &last)?;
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
                send_and_print(&storage, saved, env.as_deref())?;
            } else {
                eprintln!("Request '{}' tidak ditemukan.", name);
                process::exit(1);
            }
        }
        None => {
            // Load koleksi request dari storage
            let collection = storage.load_collection()?;

            // Ubah menjadi Vec agar mudah diakses berdasarkan indeks
            let saved_requests: Vec<(String, SavedRequest)> = collection.into_iter().collect();

            // Load environment
            let environments = storage.load_environment()?;

            // Oper data ke UI
            ui::run_app(storage, saved_requests, environments)?;
        }
    }

    Ok(())
}

fn send_and_print(
    storage: &Storage,
    saved: &SavedRequest,
    env_name: Option<&str>,
) -> Result<(), ZapError> {
    let request = ZapRequest::try_from(saved)?;
    let environments = storage.load_environment()?;

    let active_env = match env_name {
        Some(name) => {
            let found = environments.iter().find(|e| e.name == name);
            if found.is_none() {
                eprintln!("Environment '{}' tidak ditemukan di environment.json", name);
                process::exit(1);
            }
            found
        }
        None => None,
    };

    let has_manual_header = saved
        .headers
        .iter()
        .filter_map(|header| split_header(header))
        .any(|(name, _)| is_authorization(name));
    if saved.auth.is_some() && has_manual_header {
        // Ke stderr, supaya tidak tercampur dengan response.
        eprintln!("Header Authorization diabaikan, Auth yang dipakai.");
    }

    response::print_response(request.send(active_env)?);
    Ok(())
}

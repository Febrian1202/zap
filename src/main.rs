mod cli;
mod error;
mod request;
mod response;

use clap::Parser;
use cli::Cli;
use request::ZapRequest;
use std::process;

fn main() {
    // Baca argumen dari CLI
    let args = Cli::parse();

    // Siapkan struct ZapRequest
    let req = ZapRequest {
        method: args.method,
        url: args.url,
        headers: args.headers,
        body: args.body,
    };

    // Eksekusi request
    match req.send() {
        Ok(res) => response::print_response(res),
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}

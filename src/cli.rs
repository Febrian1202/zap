use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "zap", version, about = "A lightweight CLI HTTP client")]
pub struct Cli {
    pub method: String,
    pub url: String,
    #[arg(short = 'H', long = "header")]
    pub headers: Vec<String>,
    #[arg(short = 'd', long = "data")]
    pub body: Option<String>,
}

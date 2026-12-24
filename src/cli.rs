use crate::core::request::HttpMethod;
use clap::builder::PossibleValue;
use clap::{Parser, Subcommand, ValueEnum};

// Ditulis manual supaya `core` tidak perlu tahu soal clap.
impl ValueEnum for HttpMethod {
    fn value_variants<'a>() -> &'a [Self] {
        &Self::ALL
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(PossibleValue::new(self.as_str()))
    }
}

#[derive(Parser, Debug)]
#[command(name = "zap", version, about = "A lightweight CLI HTTP client")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(name = "req")]
    Request {
        #[arg(ignore_case = true)]
        method: HttpMethod,

        url: String,

        #[arg(short = 'H', long = "header")]
        headers: Vec<String>,

        #[arg(short = 'd', long = "data")]
        body: Option<String>,

        #[arg(short = 'e', long = "env")]
        env: Option<String>,
    },
    Save {
        name: String,
    },
    Run {
        name: String,
        #[arg(short = 'e', long = "env")]
        env: Option<String>,
    },
    List,
}

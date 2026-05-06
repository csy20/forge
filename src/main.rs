mod cli;
mod commands;
mod templates;
mod utils;

use clap::Parser;
use cli::ForgeCli;
use log::LevelFilter;
use std::process;

fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(LevelFilter::Info)
        .init();

    let cli = ForgeCli::parse();

    if let Err(e) = cli.run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}
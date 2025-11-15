use clap::Parser;
use error::DurError;

type Result<T> = std::result::Result<T, DurError>;
pub mod core;
pub mod utils;
pub mod cli;
pub mod error;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();

    match cli.command {
        cli::Commands::Install { pkg } => {
            match cli::try_install(&pkg) {
                Ok(()) => {}
                Err(err) => {
                    eprintln!("{}", err);
                    std::process::exit(1);
                }
            }
        }
        cli::Commands::Remove { pkg } => {println!("remove package {}", pkg);}
    }

    Ok(())
}

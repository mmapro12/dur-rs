use clap::{Parser, Subcommand};
use std::path::PathBuf;
use crate::core::{
    package::Pkgfile,
    builder::Builder,
};
use crate::error::DurError;

type Result<T> = std::result::Result<T, DurError>;

#[derive(Parser)]
#[command(name = "dur")]
#[command(version, about, long_about = None)]
#[command(about = "A fast, secure and pretty package manager made with Rust")]
pub struct Cli {
    /// Sets custom config file
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Turn debugging information on
    #[arg(short, long)]
    pub debug: bool,
    
    /// Do not print dur log messages
    #[arg(short, long)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install package 
    Install {
        /// Package name or pkgfile
        #[arg(value_name = "PKG")]
        pkg: String,
    },

    /// Remove package 
    Remove {
        /// Package name or pkgfile
        #[arg(value_name = "PKG")]
        pkg: String,
    }
}

pub fn try_install(pkg: &str) -> Result<()> {
    let pkgfile = Pkgfile::parse_from_file(pkg)?;
    println!("{}", pkgfile);

    pkgfile.validate()?;

    Builder::build_and_run(&pkgfile)?;
    Ok(())
}

use thiserror::Error;

#[derive(Error, Debug)]
pub enum DurError {
    #[error("IO error: {0}")]
    IoError(String),
    
    #[error("File not found: {0}")]
    NotFound(#[from] std::io::Error),
    
    #[error("Pkgfile format error: {0}")]
    PkgfileError(#[from] toml::de::Error),

    #[error("Parsing error: {0}")]
    ParseError(String),
    
    #[error("Pkgfile validate error: {0}")]
    ValidateError(String),
    
    #[error("Builder error : {0}")]
    BuildError(String),
}

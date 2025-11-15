use serde::{Deserialize, Serialize};
use std::fmt;
use regex::Regex;
use crate::error::DurError;

type Result<T> = std::result::Result<T, DurError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum PkgType {
    CORE,   // Packages for dur system
    OFFICAL,   // Dur's Official repo(s)
    COMM,  // Packages created by community
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SourceType {
    GITHUB,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub repotype: PkgType,
    pub sourcetype: SourceType,
    #[serde(rename = "source")]
    pub url: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    pub command: String,
    pub post_inst: String,
    pub binlink: Vec<String>, 
}

#[derive(Debug, Clone)]
pub struct BinLink {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub author: String,
    pub version: String,
    pub desc: String,
    pub deps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PkgfileRaw {
    pub package: Package,
    pub source: Source,
    pub build: Build,
}

// High level structs begins here:

#[derive(Debug, Clone)]
pub struct Pkgfile {
    pub name: String,
    pub author: String,
    pub version: String,
    pub desc: String,
    pub deps: Vec<String>,
    pub source: Source,
    pub build: String,
    pub binlink: Vec<BinLink>,
    pub post_inst: String,
}

pub trait FullPrint {
    fn full_print(&self);
}

impl Pkgfile {
    pub fn parse_from_toml(toml_content: &str) -> Result<Self> {
        let raw: PkgfileRaw = toml::from_str(toml_content)?;
        
        let mut binlinks = Vec::new();
        for link in &raw.build.binlink {
            let parts: Vec<&str> = link.split("::").collect();
            if parts.len() == 2 {
                binlinks.push(BinLink {
                    name: parts[0].into(),
                    path: parts[1].into(),
                });
            } else {
                return Err(DurError::ParseError(format!("Invalid binlink format: '{}'. Expected format: 'commandname::binarypath'", link)));
            }
        }
        
        Ok(Pkgfile {
            name: raw.package.name,
            author: raw.package.author,
            version: raw.package.version,
            desc: raw.package.desc,
            deps: raw.package.deps,
            source: raw.source,
            build: raw.build.command,
            binlink: binlinks,
            post_inst: raw.build.post_inst,
        })
    }
    
    pub fn parse_from_file(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::parse_from_toml(&content)
    }

    pub fn validate(&self) -> Result<()> {
        Pkgfile::validate_name(&self.name)?;

        Pkgfile::validate_version(&self.version)?;

        Pkgfile::validate_url_format(&self.source.url)?;

        Ok(())
    }

    fn validate_name(name: &str) -> Result<()> {
        if name.is_empty() {
            return Err(DurError::ValidateError("Package name can not be empty".to_string()));
        }

        let name_regex = Regex::new(r"^[a-zA-Z0-9\-_]+$").unwrap();
        if !name_regex.is_match(name) {
            return Err(DurError::ValidateError(
                format!("'{}' - Only char, number, - and _ can be used in name", name)
            ));
        }

        if name.len() > 50 {
            return Err(DurError::ValidateError(
                format!("'{}' - Package name can not be more than 50 characters", name)
            ));
        }

        Ok(())
    }

    fn validate_version(version: &str) -> Result<()> {
        if version.is_empty() {
            return Err(DurError::ValidateError("Version can not be empty".to_string()));
        }

        // Semantic versioning format (1.2.3, v1.2.3, 1.2.3-beta)
        let version_regex = Regex::new(r"^v?(\d+)\.(\d+)\.(\d+)(-[a-zA-Z0-9\-]+)?$").unwrap();
        if !version_regex.is_match(version) {
            return Err(DurError::ValidateError(
                format!("'{}' - Semantic versioning format error", version)
            ));
        }

        Ok(())
    }

    fn validate_url_format(url: &str) -> Result<()> {
        let parsed_url = url::Url::parse(url)
            .map_err(|_| DurError::ValidateError(format!("Can not parse: '{}'", url)))?;

        match parsed_url.scheme() {
            "http" | "https" => {},
            scheme => return Err(DurError::ValidateError(
                format!("'{}' - Only HTTP/HTTPS supported, '{}' is not supported", url, scheme)
            )),
        }

        if !url.ends_with(".tar.gz") {
            return Err(DurError::ValidateError(
                format!("'{}' - URL must end with .tar.gz", url)
            ));
        }

        Ok(())
    }

}

impl fmt::Display for Pkgfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "📦 {}@{} by {}", self.name, self.version, self.author)?;
        writeln!(f, "   {}\n", self.desc)?;
        
        writeln!(f, "🔗 Source: {}", self.source.url)?;
        writeln!(f, "🏷️ Type: {:?} ({:?})", self.source.repotype, self.source.sourcetype)?;
        
        write!(f, "📋 Dependencies: ")?;
        if self.deps.is_empty() {
            writeln!(f, "None")?;
        } else {
            writeln!(f, "{}", self.deps.join(", "))?;
        }

        Ok(())
    }
}

impl FullPrint for Pkgfile {
    fn full_print(&self) {
        println!("{}", self);
        println!("🔐 Hash: {}", self.source.hash);
        println!("\n🔨 Build Command:");
        println!("{}", self.build);
        
        if !self.post_inst.trim().is_empty() {
            println!("\n⚙️  Post Install:");
            println!("{}", self.post_inst);
        }
        
        if !self.binlink.is_empty() {
            println!("\n🔧 Binary Links:");
            for link in &self.binlink {
                println!("  {} -> {}", link.name, link.path);
            }
        }
    }
}


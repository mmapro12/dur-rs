use crate::core::package::{Pkgfile, BinLink};
use crate::error::DurError;

type Result<T> = std::result::Result<T, DurError>;

#[derive(Debug)]
pub struct Builder {
    pub script: String,
}

impl Builder {
    pub fn build_from_pkgfile(pkg: &Pkgfile) -> Result<Self> {
        let deps_str = if pkg.deps.is_empty() {
            String::new()
        } else {
            pkg.deps.join(" ")
        };

        Ok(Self {
            script: format!(r#"#!/bin/bash
set -euo pipefail

echo "🚀 Download starting..."

TEMP_DIR="$HOME/.dur/pkgs"

PKG_NAME="{name}"
PKG_VER="{ver}"
PKG_IDIR="$TEMP_DIR/$PKG_NAME-$PKG_VER"
PKG_SHA="{sha}"
SOURCE="{source}"
PKG_DEPS="{deps}"
BUILD="{build}"
POST="{post}"

echo "📦 Installing: $PKG_NAME@$PKG_VER"

# Dependencies
if [ -n "$PKG_DEPS" ]; then
    echo "📋 Installing dependencies: $PKG_DEPS"
    sudo apt update -qq
    sudo apt install -y $PKG_DEPS || {{
        echo "❌ Dependency installation failed!"
        exit 1
    }}
else
    echo "ℹ️  No dependencies required"
fi

echo "⬇️  Downloading source..."

rm -rf 

mkdir -p "$PKG_IDIR" && cd "$PKG_IDIR"

mkdir -p pkg pkgdir pkgdb

cd pkg/

# Download + Hash check (tek pipeline)
curl -fsSL "$SOURCE" -o package.tar.gz 

echo "$PKG_SHA  package.tar.gz" | sha256sum -c -

echo "📂 Extracting package..."
tar -xzf package.tar.gz --strip-components=1 || {{
    echo "❌ Extraction failed!"
    exit 1
}}

echo "🔨 Building..."
eval "$BUILD" || {{
    echo "❌ Build failed!"
    exit 1
}}

echo "⚙️  Creating bins..."
# Wrapper creator
{wrap} 

echo "🔧 Running post-install..."
if [ -n "$POST" ]; then
    eval "$POST" || {{
        echo "❌ Post-install failed!"
        exit 1
    }}
else
    echo "ℹ️  No post-install commands"
fi

mv package.tar.gz ../pkgdb/

echo "✅ $PKG_NAME@$PKG_VER installed successfully!"
"#,
                name =pkg.name,
                ver =pkg.version,
                sha = pkg.source.hash,
                source = pkg.source.url,
                deps = deps_str,
                build = pkg.build,
                wrap = Self::create_wrapper(&pkg.binlink).unwrap(),
                post = pkg.post_inst,
            )
        })
    }

    pub fn execute(&self) -> Result<()> {
        use std::process::Command;
        use std::io::Write;
        
        let mut child = Command::new("bash")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| DurError::IoError(format!("Can not start Bash: {}", e)))?;
        
        if let Some(stdin) = child.stdin.as_mut() {
            stdin.write_all(self.script.as_bytes())
                .map_err(|e| DurError::IoError(format!("Script not writed: {}", e)))?;
        }
        
        let status = child.wait()
            .map_err(|e| DurError::IoError(format!("Script wait error: {}", e)))?;
        
        if !status.success() {
            return Err(DurError::BuildError("Script down".to_string()));
        }
        
        Ok(())
    }

    pub fn preview(&self) -> &str {
        &self.script
    }

    pub fn validate_commands(pkg: &Pkgfile) -> Result<()> {
        let dangerous_patterns = [
            "rm -rf /",
            "sudo rm",
            "format",
            "del /f",
            ":(){ :|:& };:",
            "wget | bash",
            "curl | bash",
        ];
        
        let all_commands = format!("{} {}", pkg.build, pkg.post_inst);
        
        for pattern in &dangerous_patterns {
            if all_commands.contains(pattern) {
                return Err(DurError::ValidateError(
                    format!("Dangerous command: {}", pattern)
                ));
            }
        }
        
        Ok(())
    }

    pub fn create_wrapper(binlink: &Vec<BinLink>) -> Result<String> {
        let mut wrap = String::new();
        for link in binlink {
            wrap.push_str(&format!(r#"
SRC="{}"   
LINK_NAME="{}" 

sudo rm -f "/usr/local/bin/$LINK_NAME"

sudo ln -s "$(realpath "$SRC")" "/usr/local/bin/$LINK_NAME"

echo "✅ Link created: /usr/local/bin/$LINK_NAME -> $(realpath "$SRC")"
            "#,
                link.path,
                link.name,
            ));
        }
        Ok(wrap)
    }
}

impl Builder {
    pub fn from_pkgfile_safe(pkg: &Pkgfile) -> Result<Self> {
        Self::validate_commands(pkg)?;
        Self::build_from_pkgfile(pkg)
    }
    
    pub fn build_and_run(pkg: &Pkgfile) -> Result<()> {
        let builder = Self::from_pkgfile_safe(pkg)?;
        builder.execute()
    }
}

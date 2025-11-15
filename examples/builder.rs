
echo "🔨 Building..."
eval "$pkg_build" || {{
    echo "❌ Build failed!"
    return 1
}}

echo "⚙️  Creating bins..."
# Wrapper creator
eval "{}" || {{
    echo "FAILED TO CREATE WRAPPER PLEASE REINSTALL THE PROGRAM"
}}

echo "🔧 Running post-install..."
if [ -n "$pkg_pst_inst" ]; then
    eval "$pkg_pst_inst" || {{
        echo "❌ Post-install failed!"
        return 1
    }}
else
    echo "ℹ️  No post-install commands"
fi

echo "🧹 Cleaning..."
rm -f package.tar.gz

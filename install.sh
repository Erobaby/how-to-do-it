#!/bin/bash
set -e

REPO="wangchunsheng/how-to-do-it"
INSTALL_DIR="${HOME}/.local/bin"
BINARY_NAME="how"

echo "Installing how-to-do-it..."

# Detect OS
OS="$(uname -s)"
ARCH="$(uname -m)"

# Map OS and architecture to binary name
case "$OS" in
    Linux*)
        case "$ARCH" in
            x86_64) ARTIFACT="how-to-do-it-x86_64-unknown-linux-gnu" ;;
            aarch64|arm64) ARTIFACT="how-to-do-it-aarch64-unknown-linux-gnu" ;;
            *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
        esac
        ;;
    Darwin*)
        case "$ARCH" in
            x86_64) ARTIFACT="how-to-do-it-x86_64-apple-darwin" ;;
            arm64) ARTIFACT="how-to-do-it-aarch64-apple-darwin" ;;
            *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
        esac
        ;;
    *)
        echo "Unsupported OS: $OS"
        exit 1
        ;;
esac

# Get latest release version
VERSION=$(curl -s "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/')

if [ -z "$VERSION" ]; then
    echo "Failed to fetch latest release version."
    exit 1
fi

echo "Latest version: $VERSION"
echo "Downloading ${ARTIFACT}.tar.gz..."

# Create install directory
mkdir -p "$INSTALL_DIR"

# Download and extract
DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${ARTIFACT}.tar.gz"
TEMP_DIR=$(mktemp -d)

curl -L "$DOWNLOAD_URL" -o "${TEMP_DIR}/download.tar.gz"
tar -xzf "${TEMP_DIR}/download.tar.gz" -C "$TEMP_DIR"

# Install binary
mv "${TEMP_DIR}/${BINARY_NAME}" "${INSTALL_DIR}/${BINARY_NAME}"
chmod +x "${INSTALL_DIR}/${BINARY_NAME}"

# Cleanup
rm -rf "$TEMP_DIR"

# Add to shell config
SHELL_CONFIG=""
if [ -f "${HOME}/.bashrc" ]; then
    SHELL_CONFIG="${HOME}/.bashrc"
elif [ -f "${HOME}/.zshrc" ]; then
    SHELL_CONFIG="${HOME}/.zshrc"
fi

if [ -n "$SHELL_CONFIG" ]; then
    # Check if already added
    if ! grep -q "${INSTALL_DIR}" "$SHELL_CONFIG"; then
        echo "" >> "$SHELL_CONFIG"
        echo "# Added by how-to-do-it installer" >> "$SHELL_CONFIG"
        echo "export PATH=\"\${HOME}/.local/bin:\${PATH}\"" >> "$SHELL_CONFIG"
        echo "Added ${INSTALL_DIR} to PATH in ${SHELL_CONFIG}"
        echo "Please run: source ${SHELL_CONFIG}"
    fi
fi

echo ""
echo "Installation complete!"
echo "Try: how 查看当前目录下所有文件"

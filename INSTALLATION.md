# Installation Guide - Lemantiq v3.1

Complete installation instructions for all platforms.

## 📋 Prerequisites

### Required

- **Rust 1.70+**: [Install Rust](https://rustup.rs/)
- **Python 3.8+**: [Install Python](https://www.python.org/downloads/)
- **Git**: [Install Git](https://git-scm.com/downloads)

### Optional

- **Hugging Face CLI**: For downloading models
  ```bash
  pip install huggingface-hub
  ```

## 🚀 Quick Start (5 minutes)

### 1. Clone the Repository

```bash
git clone https://github.com/yourusername/lemantiq.git
cd lemantiq
```

### 2. Download the Multilingual Model

**Option A: Using Hugging Face CLI (Recommended)**

```bash
huggingface-cli download sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2 \
  --local-dir onnx/multilingual --include "onnx/*" "tokenizer.json"
```

**Option B: Manual Download**

1. Go to [Hugging Face Model Page](https://huggingface.co/sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2)
2. Download these files to `onnx/multilingual/`:
   - `onnx/model.onnx` (or `onnx/model_quantized.onnx`)
   - `tokenizer.json`

### 3. Install Python Dependencies

```bash
pip install pymupdf
```

### 4. Build Lemantiq

```bash
cargo build --release --features multilingual
```

**Build time**: ~3-5 minutes on first build

### 5. Verify Installation

```bash
.\target\release\lemantiq.exe --help
```

You should see the help message with all available commands.

## 🖥️ Platform-Specific Instructions

### Windows

**Prerequisites**:
- Visual Studio Build Tools or Visual Studio 2019+
- Rust (via rustup-init.exe)
- Python 3.8+ (from python.org or Microsoft Store)

**Build**:
```powershell
cargo build --release --features multilingual
```

**Binary location**: `.\target\release\lemantiq.exe`

### Linux

**Prerequisites**:
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install build-essential pkg-config python3 python3-pip

# Fedora/RHEL
sudo dnf install gcc python3 python3-pip

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Build**:
```bash
cargo build --release --features multilingual
```

**Binary location**: `./target/release/lemantiq`

### macOS

**Prerequisites**:
```bash
# Install Homebrew (if not installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install dependencies
brew install rust python3

# Or install Rust via rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Build**:
```bash
cargo build --release --features multilingual
```

**Binary location**: `./target/release/lemantiq`

## 📦 Installation Options

### Option 1: Build from Source (Recommended)

Follow the Quick Start guide above.

**Advantages**:
- Latest features
- Optimized for your CPU
- Full control over build options

### Option 2: Pre-built Binaries (Coming Soon)

Download from [GitHub Releases](https://github.com/yourusername/lemantiq/releases).

**Platforms**:
- Windows x64
- Linux x64
- macOS ARM64 (Apple Silicon)
- macOS x64 (Intel)

### Option 3: Docker (Coming Soon)

```bash
docker pull lemantiq/lemantiq:latest
docker run -v $(pwd)/data:/data lemantiq/lemantiq search "query" /data/index.lemantiq
```

## 🔧 Build Options

### Minimal Build (English Only)

```bash
cargo build --release
```

**Size**: ~2MB binary
**Features**: English-only semantic search

### Full Build (Multilingual)

```bash
cargo build --release --features multilingual
```

**Size**: ~117MB binary (includes model)
**Features**: 50+ languages support

### Development Build

```bash
cargo build --features multilingual
```

**Faster compilation**, but slower runtime performance.

## 🧪 Verify Installation

### 1. Check Binary

```bash
# Windows
.\target\release\lemantiq.exe --version

# Linux/macOS
./target/release/lemantiq --version
```

Expected output: `lemantiq v3.1.0`

### 2. Test Embedding

```bash
# Create a test file
echo "Hello world" > test.txt

# Build a small index
.\target\release\lemantiq.exe index test.txt test.lemantiq

# Search
.\target\release\lemantiq.exe search "hello" test.lemantiq
```

### 3. Test PDF Extraction

```bash
# Extract a sample PDF
python tools\extract_smart.py sample_pdfs output.jsonl

# Build index
.\target\release\lemantiq.exe build-json output.jsonl index.lemantiq

# Search
.\target\release\lemantiq.exe search "your query" index.lemantiq --hybrid
```

## 🚨 Troubleshooting

### "rustc not found"

**Solution**: Install Rust via [rustup.rs](https://rustup.rs/)

```bash
# Verify installation
rustc --version
cargo --version
```

### "Python not found"

**Solution**: Install Python 3.8+ and add to PATH

```bash
# Verify installation
python --version
pip --version
```

### "Model file not found"

**Solution**: Download the model to `onnx/multilingual/`

```bash
# Check if files exist
ls onnx/multilingual/
# Should show: model.onnx, tokenizer.json
```

### "Linking error" on Windows

**Solution**: Install Visual Studio Build Tools

Download from: https://visualstudio.microsoft.com/downloads/
- Select "Desktop development with C++"

### "Permission denied" on Linux/macOS

**Solution**: Make binary executable

```bash
chmod +x ./target/release/lemantiq
```

### Build takes too long

**Solution**: Use more CPU cores

```bash
# Use all available cores
cargo build --release --features multilingual -j $(nproc)
```

## 📊 System Requirements

### Minimum

- **CPU**: 2 cores, 2.0 GHz
- **RAM**: 2 GB
- **Disk**: 500 MB (binary + model)
- **OS**: Windows 10, Ubuntu 20.04, macOS 11+

### Recommended

- **CPU**: 4+ cores, 3.0+ GHz (with AVX2 support)
- **RAM**: 8 GB
- **Disk**: 1 GB + space for your documents
- **OS**: Windows 11, Ubuntu 22.04, macOS 12+

### For Large Indices (> 100k documents)

- **CPU**: 8+ cores
- **RAM**: 16 GB
- **Disk**: SSD recommended
- **OS**: 64-bit required

## 🔄 Updating

### Update to Latest Version

```bash
# Pull latest changes
git pull origin main

# Rebuild
cargo build --release --features multilingual
```

### Update Model (if needed)

```bash
# Re-download model
huggingface-cli download sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2 \
  --local-dir onnx/multilingual --include "onnx/*" "tokenizer.json"
```

## 🗑️ Uninstallation

```bash
# Remove binary
rm target/release/lemantiq*

# Remove model (optional)
rm -rf onnx/multilingual/

# Remove project directory
cd ..
rm -rf lemantiq/
```

## 📞 Support

- **Documentation**: [README.md](./README.md)
- **Issues**: [GitHub Issues](https://github.com/yourusername/lemantiq/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/lemantiq/discussions)

## 🎓 Next Steps

After installation:

1. Read the [README.md](./README.md) for usage examples
2. Check [HYBRID_SEARCH.md](./HYBRID_SEARCH.md) for hybrid search features
3. Try the [REPL_GUIDE.md](./REPL_GUIDE.md) for interactive mode
4. See [CONTRIBUTING.md](./CONTRIBUTING.md) if you want to contribute

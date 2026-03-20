# Contributing to Lemantiq

Thank you for your interest in contributing to Lemantiq! This document provides guidelines and instructions for contributing.

## 🚀 Getting Started

### Prerequisites

- Rust 1.70+
- Python 3.8+ (for PDF extraction)
- Git

### Development Setup

1. **Clone the repository**
   ```bash
   git clone https://github.com/yourusername/lemantiq.git
   cd lemantiq
   ```

2. **Download the multilingual model**
   ```bash
   huggingface-cli download sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2 \
     --local-dir onnx/multilingual --include "onnx/*" "tokenizer.json"
   ```

3. **Install Python dependencies**
   ```bash
   pip install pymupdf
   ```

4. **Build the project**
   ```bash
   cargo build --release --features multilingual
   ```

5. **Run tests**
   ```bash
   cargo test --features multilingual
   ```

## 📝 Code Style

### Rust

- Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)
- Run `cargo fmt` before committing
- Run `cargo clippy` and fix warnings
- Add documentation comments for public APIs

### Python

- Follow [PEP 8](https://pep8.org/)
- Use type hints where applicable
- Add docstrings for functions and classes

## 🔧 Development Workflow

### 1. Create a Branch

```bash
git checkout -b feature/your-feature-name
# or
git checkout -b fix/your-bug-fix
```

### 2. Make Changes

- Write clear, concise commit messages
- Keep commits focused and atomic
- Add tests for new features
- Update documentation as needed

### 3. Test Your Changes

```bash
# Run all tests
cargo test --features multilingual

# Test specific functionality
cargo test --features multilingual test_name

# Build and test manually
cargo build --release --features multilingual
.\target\release\lemantiq.exe --help
```

### 4. Submit a Pull Request

- Push your branch to GitHub
- Create a Pull Request with a clear description
- Reference any related issues
- Wait for review and address feedback

## 🐛 Reporting Bugs

### Before Submitting

- Check if the bug has already been reported
- Verify the bug exists in the latest version
- Collect relevant information (OS, Rust version, error messages)

### Bug Report Template

```markdown
**Description**
A clear description of the bug.

**To Reproduce**
Steps to reproduce the behavior:
1. Run command '...'
2. With input '...'
3. See error

**Expected Behavior**
What you expected to happen.

**Actual Behavior**
What actually happened.

**Environment**
- OS: [e.g., Windows 11, Ubuntu 22.04]
- Rust version: [e.g., 1.75.0]
- Lemantiq version: [e.g., 3.1.0]

**Additional Context**
Any other relevant information.
```

## 💡 Feature Requests

We welcome feature requests! Please:

1. Check if the feature has already been requested
2. Clearly describe the feature and its use case
3. Explain why it would be valuable
4. Consider implementation complexity

## 🧪 Testing Guidelines

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // Test implementation
        assert_eq!(result, expected);
    }
}
```

### Integration Tests

Place integration tests in `tests/` directory.

### Manual Testing Checklist

- [ ] Build succeeds without warnings
- [ ] All tests pass
- [ ] Documentation is updated
- [ ] Feature works as expected
- [ ] No performance regression

## 📚 Documentation

### Code Documentation

- Add doc comments (`///`) for public functions, structs, and modules
- Include examples in doc comments when helpful
- Keep documentation up-to-date with code changes

### User Documentation

Update relevant files:
- `README.md`: Main user guide
- `HYBRID_SEARCH.md`: Hybrid search documentation
- `REPL_GUIDE.md`: REPL mode guide
- `CHANGELOG.md`: Version history

## 🏗️ Architecture

### Key Components

- **`src/lib.rs`**: Core index structure
- **`src/embedding.rs`**: Embedding generation (ONNX)
- **`src/search.rs`**: Search algorithms (semantic, hybrid)
- **`src/index.rs`**: Index building and management
- **`src/bm25.rs`**: BM25 lexical search
- **`src/hnsw_index.rs`**: HNSW approximate nearest neighbor
- **`tools/extract_smart.py`**: PDF extraction

### Design Principles

1. **Performance**: Optimize for speed without sacrificing accuracy
2. **Simplicity**: Keep the API simple and intuitive
3. **Offline-first**: No external dependencies at runtime
4. **Multilingual**: Support 50+ languages equally well
5. **Incremental**: Support incremental updates without full rebuilds

## 🎯 Areas for Contribution

### High Priority

- [ ] Persistent HNSW cache (save to disk)
- [ ] REST API server mode
- [ ] Web UI for non-technical users
- [ ] Additional document formats (DOCX, XLSX, etc.)
- [ ] Advanced query syntax (boolean operators, phrases)

### Medium Priority

- [ ] Benchmark suite
- [ ] Performance profiling tools
- [ ] Configurable BM25 parameters
- [ ] Query expansion and spell correction
- [ ] Result highlighting

### Low Priority

- [ ] GUI application
- [ ] Cloud deployment guides
- [ ] Docker container
- [ ] Homebrew formula (macOS)
- [ ] Snap package (Linux)

## 📜 License

By contributing to Lemantiq, you agree that your contributions will be licensed under the MIT License.

## 🤝 Code of Conduct

### Our Pledge

We are committed to providing a welcoming and inclusive environment for all contributors.

### Our Standards

- Be respectful and considerate
- Welcome newcomers and help them learn
- Focus on constructive feedback
- Accept responsibility for mistakes

### Enforcement

Unacceptable behavior may result in temporary or permanent ban from the project.

## 📞 Contact

- GitHub Issues: For bugs and feature requests
- Discussions: For questions and general discussion

## 🙏 Thank You!

Your contributions make Lemantiq better for everyone. We appreciate your time and effort!

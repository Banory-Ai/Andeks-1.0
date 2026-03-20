# Architecture - lemantiq v1.0.0

## Overview

lemantiq v1 is a high-performance, offline semantic search engine. The latest architecture introduces a robust ingestion pipeline leveraging **PyMuPDF (Smart Mode)** for high-quality PDF extraction, followed by a Rust-based indexing system with advanced cleaning and semantic chunking capabilities.

## System Architecture

```
lemantiq-v1/
├── Cargo.toml                 # Dependencies (ort, zstd, lopdf, etc.)
├── tools/
│   └── extract_smart.py*      # (External) Smart extraction script -> JSONL
├── src/
│   ├── lib.rs                 # Core module exports & Index struct
│   ├── index.rs               # JSONL ingestion & Index building
│   ├── clean.rs               # Heuristic document cleaning & noise removal
│   ├── smart_chunk.rs         # Semantic chunking logic
│   ├── embed.rs               # ONNX Runtime integration (Multilingual MiniLM)
│   ├── search.rs              # Cosine similarity search
│   └── bin/
│       └── lemantiq.rs           # CLI entry point
└── onnx/
    └── multilingual/
        ├── model.q8.onnx      # Quantized embedding model
        └── tokenizer.json     # Tokenizer vocabulary
```

## Data Pipeline

### 1. Ingestion (Python/Smart Mode)
Documents (PDFs) are first processed by an external tool (PyMuPDF with heuristics) to extract structure and text.
- **Input**: Raw PDF files.
- **Output**: `pdf-segments.jsonl` (JSON Lines format).
- **Schema**: `{ "path": "...", "page": 1, "type": "text", "text": "..." }`

### 2. Indexing (Rust)
The Rust indexer consumes the JSONL stream to build the search index.

1.  **Reading**: Streams `pdf-segments.jsonl` via `src/index.rs`.
2.  **Cleaning (`src/clean.rs`)**:
    *   Applies regex patterns to remove noise (page numbers, "confidential" markers, headers/footers).
    *   Detects and removes repetitive zones across pages (statistical analysis).
3.  **Embedding (`src/embed.rs`)**:
    *   Generates 384-dimensional vectors using `paraphrase-multilingual-MiniLM-L12-v2`.
    *   Runs via **ONNX Runtime** (ort).
4.  **Quantization**:
    *   Floats are converted to `i8` (quantized) to reduce memory usage by 4x.
5.  **Storage**:
    *   The final index (`Index` struct) is serialized with `bincode`.
    *   Compressed using **Zstd** for efficient disk storage.

## Core Components

### HNSW Indexing (`src/hnsw_index.rs`)
To support large-scale search, lemantiq uses HNSW (Hierarchical Navigable Small World) built on-demand:
- **Implementation**: Uses `hnsw_rs` crate.
- **Optimization**: Custom `DistCosineI8` distance to work directly on quantized `i8` vectors.
- **On-Demand Building**: For indices with >1000 vectors, HNSW is built in-memory during the first search.
- **Performance**: Reduces search time from linear O(N) to logarithmic O(log N).
- **Trade-off**: Initial search has a one-time overhead to build the graph, but subsequent searches are extremely fast.

### Index Structure (`src/lib.rs`)
The index is a monolithic structure optimized for fast loading and search:
```rust
pub struct Index {
    pub docs: Vec<String>,         // Source file paths
    pub chunks: Vec<String>,       // Cleaned text segments
    pub vecs: Vec<Embedding>,      // Quantized embeddings (i8)
    pub cluster_map: Vec<usize>,   // Mapping chunk -> cluster (optional)
}
```

### Document Cleaner (`src/clean.rs`)
Ensures high-quality search results by removing non-content text:
- **Regex Patterns**: Targets common artifacts like "Page X/Y", "Official Use Only", etc.
- **Repetition Detection**: Identifies lines that appear on multiple pages (likely headers/footers) and excludes them.

### Smart Chunking (`src/smart_chunk.rs`)
*Experimental feature for raw text processing:*
- Splits text into sentences.
- Groups sentences based on semantic similarity (cosine distance of embeddings).
- Merges groups into chunks within a target character window (e.g., 350 chars).

## Feature Flags

The project uses Cargo features to manage dependencies:
```toml
[features]
default = ["multilingual"]
multilingual = ["ort", "tokenizers", "serde_json", "lazy_static", "ndarray"]
```

## Performance & Specs

- **Model**: `paraphrase-multilingual-MiniLM-L12-v2` (Quantized q8, ~115MB).
- **Embedding Dimension**: 384.
- **Search Speed**: ~50μs per query (in-memory).
- **Storage**: Zstd compression yields high density indices.

## Build & Run

```bash
# Build with optimizations
cargo build --release

# Run indexing (requires pre-generated JSONL)
./target/release/lemantiq build-json pdf-segments.jsonl index.lemantiq

# Search
./target/release/lemantiq search index.lemantiq "query text"
```

## Future Roadmap

- **Direct PDF Ingestion**: Integrate `lopdf` or `pdfium` directly into Rust to remove the Python dependency.
- **Hybrid Search**: Combine dense retrieval (embeddings) with sparse retrieval (BM25).
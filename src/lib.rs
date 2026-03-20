pub mod bin384;
pub mod chunk;
pub mod embedding;
pub mod embed;
pub mod search;
pub mod segment; 
pub mod index;
pub mod smart_chunk;
pub mod clean;
pub mod quality;
pub mod hnsw_index;
pub mod bm25;
pub mod pdf_extract;
pub mod docx_extract;
pub mod xlsx_extract;

use serde::{Deserialize, Serialize};

/// Structure unique de l'index (partagée par index.rs et search.rs)
#[derive(Serialize, Deserialize)]
pub struct Index {
    pub docs: Vec<String>,         // Chemins des fichiers
    pub chunks: Vec<String>,       // Textes des chunks
    pub vecs: Vec<embedding::Embedding>, // Embeddings i8
    pub cluster_map: Vec<usize>,   // Mapping chunk -> cluster
    #[serde(default)]
    pub bm25: bm25::BM25Index,     // Index lexical pour recherche hybride
}

pub use embedding::Embedding;
pub use index::{build_index, check_index, DeltaEntry, append_delta, consolidate_index, import_pdf, import_docx, import_xlsx, import_txt, sync_directory, clean_windows_path};
pub use search::{search, SearchResult, LoadedIndex};
pub use smart_chunk::SmartOptions;
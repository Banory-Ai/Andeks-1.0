use anyhow::Result;
use std::fs;
use std::path::Path;
use crate::embedding::Embedding;
use crate::bin384::{Bin384, Vec384, search_binary, cosine_i8};
use crate::Index;
use crate::index::clean_windows_path;
use crate::hnsw_index::HnswIndex;
use rayon::prelude::*;

pub type Score = (u32, f32);

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SearchResult {
    pub score: f32,
    pub document: String,
    pub snippet: String,
}

pub struct LoadedIndex {
    pub index: Index,
    pub hnsw: Option<HnswIndex>,
    pub deleted_docs: std::collections::HashSet<String>,
}

impl LoadedIndex {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        let decompressed = zstd::decode_all(&bytes[..])?;
        let mut index: Index = bincode::deserialize(&decompressed)?;
        let mut deleted_docs = std::collections::HashSet::new();
        
        // Load delta if exists
        let delta_path = path.with_extension("lemantiq.delta");
        if delta_path.exists() {
            use std::io::Read;
            let mut file = fs::File::open(delta_path)?;
            let mut count_ins = 0;
            let mut count_del = 0;
            loop {
                let mut len_buf = [0u8; 4];
                if file.read_exact(&mut len_buf).is_err() { break; }
                let len = u32::from_le_bytes(len_buf) as usize;
                let mut buf = vec![0u8; len];
                file.read_exact(&mut buf)?;
                
                match bincode::deserialize(&buf)? {
                    crate::index::DeltaEntry::Insert { doc, chunk, vec } => {
                        let chunk_idx = index.vecs.len() as u32;
                        index.docs.push(doc);
                        index.chunks.push(chunk.clone());
                        index.vecs.push(vec);
                        index.cluster_map.push(index.vecs.len() - 1);
                        // ✅ FIX: Also add to BM25 index for lexical search
                        index.bm25.add_chunk(chunk_idx, &chunk);
                        count_ins += 1;
                    },
                    crate::index::DeltaEntry::Delete { doc } => {
                        deleted_docs.insert(doc);
                        count_del += 1;
                    }
                }
            }
            // Finalize BM25 after adding delta chunks
            if count_ins > 0 {
                index.bm25.finalize();
            }
            println!("📦 Loaded delta: {} inserts, {} deletes", count_ins, count_del);
        }

        let hnsw = if index.vecs.len() > 1000 {
            println!("🚀 Building HNSW index for {} vectors...", index.vecs.len());
            let h = HnswIndex::new(16, 100, index.vecs.len());
            // Note: HNSW will contain deleted vectors, but we filter them out in search results
            h.insert(&index.vecs);
            Some(h)
        } else {
            None
        };
        
        Ok(Self { index, hnsw, deleted_docs })
    }

    fn search_internal(&self, query: &[f32; 384], k: usize) -> Vec<(usize, f32)> {
        let query_i8 = Embedding::from_f32(query);
        let search_k = k * 2;
        
        let scored: Vec<(usize, f32)> = if let Some(h) = &self.hnsw {
            h.search(&query_i8.vec, search_k)
        } else {
            let mut scored: Vec<(usize, f32)> = self.index
                .vecs
                .iter()
                .enumerate()
                .map(|(i, e)| (i, cosine(&query_i8.to_f32(), &e.to_f32())))
                .collect();
            scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            scored.truncate(search_k);
            scored
        };

        scored
            .into_iter()
            .map(|(cluster_id, score)| {
                let doc_idx = self.index.cluster_map.iter().position(|&c| c == cluster_id).unwrap();
                (doc_idx, score)
            })
            .filter(|(doc_idx, _)| !self.deleted_docs.contains(&self.index.docs[*doc_idx]))
            .take(k)
            .collect()
    }

    pub fn search(&self, query: &[f32; 384], k: usize) -> Vec<SearchResult> {
        self.search_internal(query, k)
            .into_iter()
            .map(|(doc_idx, score)| {
                SearchResult {
                    score,
                    document: clean_windows_path(&self.index.docs[doc_idx]),
                    snippet: self.index.chunks[doc_idx].chars().take(300).collect::<String>() + "...",
                }
            })
            .collect()
    }

    /// Calcule un score lexical robuste (tolérant à l'OCR sale)
    fn calculate_lexical_score(query: &str, text: &str) -> f32 {
        let query_lower = query.to_lowercase();
        let text_lower = text.to_lowercase();
        
        // On prépare une version "au laser" du texte (seulement chiffres et lettres, collés)
        // Ça permet de trouver "202- 123" avec la requête "202123" ou "usaid. gov" avec "usaid.gov"
        let text_alphanum: String = text_lower.chars().filter(|c| c.is_alphanumeric()).collect();

        let query_tokens: Vec<&str> = query_lower.split_whitespace()
            .filter(|t| t.len() >= 4)
            .collect();
        
        if query_tokens.is_empty() {
            return 0.0;
        }

        let mut matches = 0;

        for token in &query_tokens {
            // 1. Essai Standard (Exact)
            if text_lower.contains(token) {
                matches += 1;
                continue;
            }

            // 2. Essai "Nettoyé" (Si l'OCR a mis des espaces ou tirets en trop)
            let token_clean: String = token.chars().filter(|c| c.is_alphanumeric()).collect();
            
            // On ne fait ça que si le token nettoyé reste significatif (> 3 caractères)
            if token_clean.len() >= 4 && text_alphanum.contains(&token_clean) {
                matches += 1;
            }
        }

        matches as f32 / query_tokens.len() as f32
    }

    pub fn search_hybrid(&self, query_vec: &[f32; 384], query_text: &str, k: usize) -> Vec<SearchResult> {
        const BRUTE_FORCE_THRESHOLD: usize = 200_000;
        
        // 1. Vector Search (Adaptive Strategy)
        // For indices < 200k chunks: Brute force scan (exact, finds everything)
        // For indices ≥ 200k chunks: HNSW with large net (fast, approximate)
        let vec_results: Vec<(usize, f32)> = if self.index.vecs.len() < BRUTE_FORCE_THRESHOLD {
            // EXACT MODE: Scan all vectors
            // This guarantees we find "Susan Wright" even if semantically ranked #50000
            let query_i8 = Embedding::from_f32(query_vec);
            self.index.vecs.par_iter()
                .enumerate()
                .map(|(i, e)| (i, cosine(&query_i8.to_f32(), &e.to_f32())))
                .collect()
        } else {
            // APPROXIMATE MODE: Use HNSW for large indices
            self.search_internal(query_vec, k * 10) // Larger net for better recall
        };
        
        // 2. Lexical Search (Brute Force Robust Scan)
        // We scan all chunks because OCR errors (spaces, hyphens) break token-based indexing.
        // Using rayon for parallel processing makes this very fast even for 100k+ chunks.
        let lexical_ratios: Vec<(usize, f32)> = self.index.chunks.par_iter()
            .enumerate()
            .filter_map(|(i, chunk)| {
                let score = Self::calculate_lexical_score(query_text, chunk);
                if score > 0.0 {
                    Some((i, score))
                } else {
                    None
                }
            })
            .collect();

        // 3. Boost Logic (Tiered Bonus)
        let mut final_scores: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();

        // Initialize with Vector Scores
        for (doc_idx, score) in vec_results {
             final_scores.insert(doc_idx, score);
        }

        // Apply Bonus based on Ratio
        for (doc_idx, ratio) in lexical_ratios {
            // Filter deleted
            if self.deleted_docs.contains(&self.index.docs[doc_idx]) { continue; }
            
            // If doc was not in vector results, it starts at 0.0
            let current_score = final_scores.entry(doc_idx).or_insert(0.0);
            
            if ratio >= 0.99 {
                // CAS 1 : CODE EXACT / MATCH PARFAIT -> Override total
                *current_score += 3.0;
            } else if ratio > 0.6 {
                // CAS 2 : Beaucoup de mots importants -> Bonus moyen
                *current_score += 0.2;
            } else if ratio > 0.0 {
                // CAS 3 : Quelques mots -> Tout petit bonus
                *current_score += 0.05;
            }
        }

        // Sort and format
        let mut final_results: Vec<_> = final_scores.into_iter().collect();
        final_results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        
        final_results
            .into_iter()
            .filter(|(_, score)| *score > 0.1) // Filter very low scores
            .take(k)
            .map(|(doc_idx, score)| {
                 SearchResult {
                    score,
                    document: clean_windows_path(&self.index.docs[doc_idx]),
                    snippet: self.index.chunks[doc_idx].chars().take(300).collect::<String>() + "...",
                }
            })
            .collect()
    }
}

pub fn search(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    let start = std::time::Instant::now();
    let loaded = LoadedIndex::load(index_path)?;
    let results = loaded.search(query, k);
    let elapsed = start.elapsed();
    println!("Search done in {:.3} ms", elapsed.as_secs_f64() * 1000.0);
    Ok(results)
}

// VERSION RESCORED : Retourne TOUS les chunks des top clusters
#[cfg(feature = "multilingual")]
pub fn search_rescored(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    let start = std::time::Instant::now();
    let bytes = fs::read(index_path)?;
    let decompressed = zstd::decode_all(&bytes[..])?;
    let index: Index = bincode::deserialize(&decompressed)?;

    let query_i8 = Embedding::from_f32(query);
    
    // 1. Trouver les top clusters (build HNSW on-demand for large indices)
    let scored: Vec<(usize, f32)> = if index.vecs.len() > 1000 {
        println!("🚀 Building HNSW index for {} vectors...", index.vecs.len());
        let hnsw = HnswIndex::new(16, 100, index.vecs.len());
        hnsw.insert(&index.vecs);
        hnsw.search(&query_i8.vec, k)
    } else {
        let mut scored: Vec<(usize, f32)> = index
            .vecs
            .iter()
            .enumerate()
            .map(|(i, e)| (i, cosine(&query_i8.to_f32(), &e.to_f32())))
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        scored.truncate(k);
        scored
    };

    // 2. Pour chaque cluster, collecter TOUS ses chunks
    let mut all_results = Vec::new();
    
    for (cluster_id, cluster_score) in scored {
        // Trouver tous les indices de chunks qui appartiennent à ce cluster
        let chunk_indices: Vec<usize> = index
            .cluster_map
            .iter()
            .enumerate()
            .filter(|(_, &c)| c == cluster_id)
            .map(|(idx, _)| idx)
            .collect();

        println!("📦 Cluster {} (score {:.3}) contains {} chunks from {:?}", 
                 cluster_id, 
                 cluster_score,
                 chunk_indices.len(),
                 index.docs.get(chunk_indices[0]).unwrap_or(&"unknown".to_string()));

        // Ajouter TOUS les chunks de ce cluster aux résultats
        for doc_idx in chunk_indices {
            let chunk_text = &index.chunks[doc_idx];
            all_results.push(SearchResult {
                score: cluster_score,
                document: clean_windows_path(&index.docs[doc_idx]),
                snippet: if chunk_text.len() > 300 {
                    chunk_text.chars().take(297).collect::<String>() + "..."
                } else {
                    chunk_text.clone()
                },
            });
        }
    }

    let elapsed = start.elapsed();
    println!("Search done in {:.3} ms", elapsed.as_secs_f64() * 1000.0);

    // On garde tous les résultats (pas de truncate) pour voir tous les chunks pertinents
    Ok(all_results)
}

#[cfg(not(feature = "multilingual"))]
pub fn search_rescored(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    anyhow::bail!("--precise requires multilingual feature. Rebuild with --features multilingual")
}

pub fn search_fast(q: &[f32; 384], bin_base: &[Bin384], i8_base: &[Vec384], k: usize) -> Vec<Score> {
    let mut q_i8 = [0i8; 384];
    for (i, &x) in q.iter().enumerate() {
        q_i8[i] = (x * 127.0) as i8;
    }
    let top100 = search_binary(&q_i8, bin_base, 100);
    let mut refined: Vec<_> = top100
        .into_iter()
        .map(|(idx, _)| {
            let score = cosine_i8(&q_i8, &i8_base[idx as usize]);
            (idx, score)
        })
        .collect();
    refined.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    refined.truncate(k);
    refined
}

fn cosine(a: &[f32; 384], b: &[f32; 384]) -> f32 {
    let mut num = 0.0;
    let mut den_a = 0.0;
    let mut den_b = 0.0;
    for i in 0..384 {
        num += a[i] * b[i];
        den_a += a[i] * a[i];
        den_b += b[i] * b[i];
    }
    num / (den_a.sqrt() * den_b.sqrt())
}


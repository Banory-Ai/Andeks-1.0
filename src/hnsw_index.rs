use anyhow::Result;
use hnsw_rs::prelude::*;
use std::path::Path;
use std::sync::Arc;
use crate::embedding::Embedding;

/// Wrapper pour la distance Cosine sur des vecteurs i8
#[derive(Clone)]
pub struct DistCosineI8;

impl Distance<i8> for DistCosineI8 {
    fn eval(&self, va: &[i8], vb: &[i8]) -> f32 {
        let mut num = 0.0;
        let mut den_a = 0.0;
        let mut den_b = 0.0;
        
        for i in 0..va.len() {
            let a = va[i] as f32;
            let b = vb[i] as f32;
            num += a * b;
            den_a += a * a;
            den_b += b * b;
        }
        
        if den_a == 0.0 || den_b == 0.0 {
            return 1.0;
        }

        let sim = num / (den_a.sqrt() * den_b.sqrt());
        (1.0 - sim).max(0.0)
    }
}

pub struct HnswIndex {
    pub hnsw: Arc<Hnsw<'static, i8, DistCosineI8>>,
}

impl HnswIndex {
    pub fn new(max_nb_connection: usize, ef_construction: usize, max_elements: usize) -> Self {
        let hnsw = Hnsw::new(
            max_nb_connection, 
            max_elements,
            16, 
            ef_construction,
            DistCosineI8
        );
        Self { hnsw: Arc::new(hnsw) }
    }

    pub fn insert(&self, data: &[Embedding]) {
        let data_vecs: Vec<Vec<i8>> = data.iter()
            .map(|e| e.vec.to_vec())
            .collect();
            
        let data_refs: Vec<(&Vec<i8>, usize)> = data_vecs.iter()
            .enumerate()
            .map(|(i, v)| (v, i))
            .collect();

        self.hnsw.parallel_insert(&data_refs);
    }

    /// Save is a no-op for now - HNSW index is built on-demand
    /// In future versions, we could implement custom serialization
    pub fn save(&self, _path: &Path) -> Result<()> {
        // Note: hnsw_rs 0.3.3 doesn't provide easy serialization
        // The index will be rebuilt on load
        Ok(())
    }

    /// Load creates a new empty index - actual data will be inserted by caller
    pub fn load(_path: &Path) -> Result<Self> {
        // Return a placeholder - caller should rebuild the index
        Err(anyhow::anyhow!("HNSW index must be rebuilt from embeddings"))
    }

    pub fn search(&self, query: &[i8], k: usize) -> Vec<(usize, f32)> {
        let results = self.hnsw.search(query, k, 200);
        results.into_iter()
            .map(|n| (n.d_id, 1.0 - n.distance))
            .collect()
    }
}

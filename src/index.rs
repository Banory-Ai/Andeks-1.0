//! src/index.rs
//! Remplacement : on lit un flux JSONL (Docling) au lieu de parcourir
//! les fichiers et de faire un découpage « bête ».

use anyhow::Result;
use std::fs;
use std::path::Path;
use std::io::BufReader;

use crate::clean::DocumentCleaner;
use crate::embed::embed;
use crate::embedding::Embedding;
use crate::Index;

/// Nettoie le préfixe \\?\ des chemins Windows étendus
/// Transforme "\\?\C:\Users\..." en "C:\Users\..."
pub fn clean_windows_path(path: &str) -> String {
    if path.starts_with(r"\\?\") {
        path[4..].to_string()
    } else {
        path.to_string()
    }
}

/// ---------- Module local : lecture JSONL ----------
mod segment {
    use serde::Deserialize;
    use std::io::BufRead;

    #[derive(Debug, Deserialize)]
    pub struct Segment {
        pub path: String,
        pub page: u32,
        #[serde(rename = "type")]
        pub kind: String,
        pub text: String,
    }

    pub fn read_segments<R: BufRead>(reader: R) -> impl Iterator<Item = Segment> {
        reader.lines()
            .filter_map(|l| l.ok())
            .filter_map(|l| {
                match serde_json::from_str(&l) {
                    Ok(seg) => Some(seg),
                    Err(e) => {
                        eprintln!("❌ Erreur parsing JSON: {} - Ligne: {}", e, &l[..l.len().min(100)]);
                        None
                    }
                }
            })
    }
}

/// ---------- Extraction Docling → JSONL ----------
/// On lit le fichier jsonl produit par : python tools/extract.py pdf/ > pdf-segments.jsonl
pub fn build_index(jsonl_path: &Path, out: &Path) -> Result<()> {
    let _cleaner = DocumentCleaner::new();
    let mut docs = Vec::new();
    let mut chunks = Vec::new();
    let mut vecs = Vec::new();
    let mut cluster_map = Vec::new();
    let mut bm25 = crate::bm25::BM25Index::new();

    // 1. Ouvre le fichier JSONL
    let file = fs::File::open(jsonl_path)?;
    eprintln!("📁 JSONL path : {}", jsonl_path.display());

    // 2. Compte les lignes (lecture consommante, on rouvre après)
    let count = {
    use std::io::BufRead;
    let tmp = fs::File::open(jsonl_path)?;
    BufReader::new(tmp).lines().count()
};
    eprintln!("📁 Lignes lues : {}", count);

    // 3. Lecture réelle pour l’indexation
    let segments = segment::read_segments(BufReader::new(file));
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();

    for seg in segments {
        // Docling a déjà nettoyé le texte, on fait juste un trim basique
        let cleaned = seg.text.trim().to_string();
        
        // Filtrer seulement les segments vraiment vides ou trop courts
        if cleaned.len() < 10 {
            continue;
        }

        // Utiliser smart_chunk pour découper intelligemment si nécessaire
        let sub_chunks = crate::smart_chunk::smart_chunk(
            &seg.path, 
            &cleaned, 
            &empty_set, 
            &chunk_opts
        );

        for sub in sub_chunks {
            // On ré-vérifie la taille après découpage
            if sub.text.len() < 10 { continue; }

            let embedding = embed(&sub.text)?;
            let embedding_i8 = Embedding::from_f32(&embedding);

            docs.push(sub.path); // Le path peut être le même pour plusieurs chunks
            chunks.push(sub.text.clone());
            vecs.push(embedding_i8);
            cluster_map.push(vecs.len() - 1);
            
            // Add to BM25 index
            bm25.add_chunk((vecs.len() - 1) as u32, &sub.text);

            if vecs.len() % 100 == 0 {
                use std::io::Write;
                print!("\r⏳ Processed {} chunks...", vecs.len());
                std::io::stdout().flush().ok();
            }
        }
    }
    println!(); // Newline after loop

    bm25.finalize();

    let index = Index {
        docs,
        chunks,
        vecs,
        cluster_map,
        bm25,
    };

    let encoded = bincode::serialize(&index)?;
    let compressed = zstd::encode_all(&encoded[..], 3)?;
    fs::write(out, compressed)?;

    println!("✅ Index built: {} documents, {} chunks", index.docs.len(), index.chunks.len());
    println!("ℹ️  HNSW index will be built on-demand during search for optimal performance");
    Ok(())
}

/// ---------- Vérification rapide ----------
pub fn check_index(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    let decompressed = zstd::decode_all(&bytes[..])?;
    let index: Index = bincode::deserialize(&decompressed)?;
    Ok(format!("{} documents, {} chunks", index.docs.len(), index.chunks.len()))
}

/// ---------- Export CSV des chunks d’un fichier ----------
pub fn export_file_chunks(pattern: &str, index_path: &Path, csv_path: &Path) -> Result<()> {
    use std::io::Write;
    let bytes = fs::read(index_path)?;
    let decompressed = zstd::decode_all(&bytes[..])?;
    let index: Index = bincode::deserialize(&decompressed)?;

    let mut w = fs::File::create(csv_path)?;
    writeln!(w, "score,document,snippet")?;
    for (i, chunk) in index.chunks.iter().enumerate() {
        if index.docs[i].contains(pattern) {
            writeln!(w, "\"{}\",\"{}\",\"{}\"",
                     1.0,
                     index.docs[i],
                     chunk.replace('"', "\"\""))?;
        }
    }
    Ok(())
}

/// ---------- Gestion Delta (Insert Incremental) ----------
/// ---------- Gestion Delta (Insert Incremental) ----------
#[derive(serde::Serialize, serde::Deserialize)]
pub enum DeltaEntry {
    Insert {
        doc: String,
        chunk: String,
        vec: Embedding,
    },
    Delete {
        doc: String,
    },
}

pub fn append_delta(index_path: &Path, entry: &DeltaEntry) -> Result<()> {
    use std::io::Write;
    // Le fichier delta est index.lemantiq.delta (si index est index.lemantiq)
    // On utilise un format simple : [u32 len][bytes]
    let delta_path = index_path.with_extension("lemantiq.delta");
    
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(delta_path)?;
    
    let bytes = bincode::serialize(entry)?;
    let len = bytes.len() as u32;
    
    file.write_all(&len.to_le_bytes())?;
    file.write_all(&bytes)?;
    
    Ok(())
}

/// ---------- Import PDF unique (Extraction mémoire) ----------
pub fn import_pdf(pdf_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::pdf_extract::PdfExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = PdfExtractor::new()?;
    let extraction = extractor.extract(pdf_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&extraction.path);
    
    let mut entries = Vec::new();
    
    for seg in extraction.segments {
        let cleaned = seg.text.trim().to_string();
        if cleaned.len() < 10 { continue; }
        
        let sub_chunks = crate::smart_chunk::smart_chunk(
            &path_str,
            &cleaned,
            &empty_set,
            &chunk_opts
        );
        
        for sub in sub_chunks {
            if sub.text.len() < 10 { continue; }
            
            let embedding = embed(&sub.text)?;
            let embedding_i8 = Embedding::from_f32(&embedding);
            
            entries.push(DeltaEntry::Insert {
                doc: sub.path,
                chunk: sub.text,
                vec: embedding_i8,
            });
        }
    }
    
    Ok(entries)
}

/// ---------- Import DOCX (Extraction mémoire) ----------
pub fn import_docx(docx_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::docx_extract::DocxExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = DocxExtractor::new()?;
    let text = extractor.extract(docx_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&docx_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let embedding = embed(&chunk.text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Import XLSX (Extraction mémoire) ----------
pub fn import_xlsx(xlsx_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::xlsx_extract::XlsxExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = XlsxExtractor::new()?;
    let text = extractor.extract(xlsx_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&xlsx_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let embedding = embed(&chunk.text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Import TXT (Extraction mémoire) ----------
pub fn import_txt(txt_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let text = std::fs::read_to_string(txt_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&txt_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let embedding = embed(&chunk.text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Synchronisation de dossier ----------
pub fn sync_directory(dir_path: &Path, index_path: &Path) -> Result<(usize, usize, usize)> {
    use walkdir::WalkDir;
    use std::collections::HashSet;

    println!("🔄 Synchronizing directory: {}", dir_path.display());

    // Clean dir path for comparison (identify files belonging to this sync scope)
    let abs_dir = std::fs::canonicalize(dir_path).unwrap_or(dir_path.to_path_buf());
    let dir_scope = clean_windows_path(&abs_dir.to_string_lossy());

    // 1. Charger l'index existant pour savoir ce qu'on a déjà
    let existing_docs: HashSet<String> = if index_path.exists() {
        let bytes = std::fs::read(index_path)?;
        let decompressed = zstd::decode_all(&bytes[..])?;
        let index: crate::Index = bincode::deserialize(&decompressed)?;
        index.docs.into_iter().collect()
    } else {
        HashSet::new()
    };

    let mut added_files = 0;
    let mut skipped_files = 0;
    let mut found_files_in_dir = HashSet::new();
    let mut to_add = Vec::new();

    // 2. Parcourir le dossier récursivement
    let mut total_files = 0;
    let mut supported_files = 0;
    
    for entry in WalkDir::new(dir_path).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        
        if !path.is_file() {
            continue;
        }
        total_files += 1;

        // Normaliser le chemin pour la comparaison
        let abs_path = std::fs::canonicalize(path).unwrap_or(path.to_path_buf());
        let path_str = clean_windows_path(&abs_path.to_string_lossy());
        
        // Mark as found using CLEAN path
        found_files_in_dir.insert(path_str.clone());

        // Vérifier si c'est un type de fichier supporté
        let extension = path.extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase());
        
        let is_supported = matches!(
            extension.as_deref(),
            Some("pdf") | Some("docx") | Some("xlsx") | Some("txt")
        );
        
        if !is_supported {
            continue;
        }
        
        supported_files += 1;
        
        // We compare using CLEAN paths
        if existing_docs.contains(&path_str) {
            // println!("⏭️  Already indexed: {}", path.display());
            skipped_files += 1;
            continue;
        }

        // Importer selon le type de fichier
        // Collect files to add in a list for parallel processing
        to_add.push((abs_path, extension, path_str));
    }

    // 2.5 Process Additions in PARALLEL using Rayon
    // We separate Extraction/Embedding (Heavy CPU) from Writing (I/O)
    use rayon::prelude::*;
    use std::sync::mpsc::channel;

    let (sender, receiver) = channel();
    
    // We use a parallel iterator to process files
    // The writer runs in the current thread (or we could spawn one, but waiting is simpler here)
    // Actually, simplest pattern: 
    // Spwan writer thread, run par_iter in main, join writer.
    
    let delta_path_base = index_path.to_path_buf();
    let writer_handle = std::thread::spawn(move || -> Result<usize> {
        let mut count = 0;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(delta_path_base.with_extension("lemantiq.delta"))?;
            
        while let Ok(entries) = receiver.recv() {
            for entry in entries {
                let bytes = bincode::serialize(&entry)?;
                let len = bytes.len() as u32;
                use std::io::Write;
                file.write_all(&len.to_le_bytes())?;
                file.write_all(&bytes)?;
                count += 1;
            }
        }
        Ok(count)
    });

    println!("🚀 Starting parallel extraction for {} files...", to_add.len());

    to_add.par_iter().for_each_with(sender, |s, (abs_path, extension, path_str)| {
        let result = match extension.as_deref() {
            Some("pdf") => import_pdf(abs_path),
            Some("docx") => import_docx(abs_path),
            Some("xlsx") => import_xlsx(abs_path),
            Some("txt") => import_txt(abs_path),
            _ => Ok(vec![]),
        };

        match result {
            Ok(entries) => {
                if !entries.is_empty() {
                    println!("✅ Extracted {} chunks from {}", entries.len(), path_str);
                    s.send(entries).ok(); // Send to writer
                }
            },
            Err(e) => eprintln!("❌ Error importing {}: {}", path_str, e),
        }
    });

    // Close channel by dropping sender (happens when par_iter finishes)
    // Wait for writer to finish
    if let Ok(count) = writer_handle.join().unwrap() {
        added_files = count;
    }

    // 3. Detect Deletions & Moves
    // Any doc that starts with `dir_scope` AND is in `existing_docs` BUT NOT in `found_files_in_dir` is considered deleted.
    let mut deleted_files = 0;
    for doc in &existing_docs {
        // Robust deletion logic:
        // 1. Clean the doc path from index (it might be dirty from old indexer ver)
        let clean_doc = clean_windows_path(doc);
        
        // 2. Check if it belongs to the current sync scope using CLEAN paths
        // This ensures we don't accidentally check files outside this folder
        if clean_doc.starts_with(&dir_scope) {
             // 3. Check if we found it on disk during this scan
             if !found_files_in_dir.contains(&clean_doc) {
                 println!("🗑️  Detected missing file (deleted/moved): {}", clean_doc);
                 
                 // IMPORTANT: Delete using the ORIGINAL doc key (from existing_docs) 
                 // because the deletion filter checks against stored values.
                 let entry = DeltaEntry::Delete { doc: doc.clone() };
                 append_delta(index_path, &entry)?;
                 deleted_files += 1;
             }
        }
    }

    println!("📊 Scan complete: {} total files scaned", total_files);

    println!("📊 Summary: {} added, {} skipped, {} deleted", 
             added_files, skipped_files, deleted_files);

    Ok((added_files, skipped_files, deleted_files))
}

pub fn consolidate_index(index_path: &Path) -> Result<()> {
    use std::io::Read;
    use std::collections::HashSet;
    
    let delta_path = index_path.with_extension("lemantiq.delta");
    
    if !delta_path.exists() {
        println!("ℹ️  No delta file found, nothing to consolidate");
        return Ok(());
    }
    
    // 1. Load main index
    let bytes = fs::read(index_path)?;
    let decompressed = zstd::decode_all(&bytes[..])?;
    let mut index: Index = bincode::deserialize(&decompressed)?;
    
    println!("📦 Loading delta from {}...", delta_path.display());
    
    // 2. Load delta and collect changes
    let mut file = fs::File::open(&delta_path)?;
    let mut inserts = Vec::new();
    let mut deletes = HashSet::new();
    let mut count_ins = 0;
    let mut count_del = 0;
    
    loop {
        let mut len_buf = [0u8; 4];
        if file.read_exact(&mut len_buf).is_err() { break; }
        let len = u32::from_le_bytes(len_buf) as usize;
        let mut buf = vec![0u8; len];
        file.read_exact(&mut buf)?;
        
        match bincode::deserialize(&buf)? {
            DeltaEntry::Insert { doc, chunk, vec } => {
                inserts.push((doc, chunk, vec));
                count_ins += 1;
            },
            DeltaEntry::Delete { doc } => {
                deletes.insert(doc);
                count_del += 1;
            }
        }
    }
    
    println!("✅ Delta loaded: {} inserts, {} deletes", count_ins, count_del);

    // 3. Apply deletions (Hard Delete during consolidation)
    if !deletes.is_empty() {
        let mut new_docs = Vec::new();
        let mut new_chunks = Vec::new();
        let mut new_vecs = Vec::new();
        let mut new_cluster_map = Vec::new();
        
        let old_len = index.docs.len();
        
        for i in 0..old_len {
            if !deletes.contains(&index.docs[i]) {
                new_docs.push(index.docs[i].clone());
                new_chunks.push(index.chunks[i].clone());
                new_vecs.push(index.vecs[i].clone());
                new_cluster_map.push(new_vecs.len() - 1);
            }
        }
        
        index.docs = new_docs;
        index.chunks = new_chunks;
        index.vecs = new_vecs;
        index.cluster_map = new_cluster_map;
        
        println!("🗑️  Removed documents matching {} patterns", deletes.len());
    }

    // 4. Apply insertions
    for (doc, chunk, vec) in inserts {
        // Don't insert if it was deleted in the same delta batch (simple logic)
        if !deletes.contains(&doc) {
            index.docs.push(doc);
            index.chunks.push(chunk);
            index.vecs.push(vec);
            index.cluster_map.push(index.vecs.len() - 1);
        }
    }
    
    // 5. Rebuild BM25 index
    println!("🔄 Rebuilding BM25 index...");
    let mut bm25 = crate::bm25::BM25Index::new();
    for (i, chunk) in index.chunks.iter().enumerate() {
        bm25.add_chunk(i as u32, chunk);
    }
    bm25.finalize();
    index.bm25 = bm25;

    // 6. Save consolidated index
    let encoded = bincode::serialize(&index)?;
    let compressed = zstd::encode_all(&encoded[..], 3)?;
    fs::write(index_path, compressed)?;
    
    // 6. Remove delta file
    fs::remove_file(&delta_path)?;
    
    println!("✅ Consolidated index saved: {} documents, {} chunks", 
             index.docs.len(), index.chunks.len());
    println!("🗑️  Delta file removed");
    
    Ok(())
}
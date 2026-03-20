use anyhow::{Context, Result};
use pdfium_render::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Segment de texte extrait d'un PDF
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfSegment {
    pub page: u16,
    pub text: String,
    #[serde(rename = "type")]
    pub segment_type: String,
}

/// Résultat d'extraction d'un document PDF
#[derive(Debug)]
pub struct PdfExtraction {
    pub path: String,
    pub segments: Vec<PdfSegment>,
}

/// Extracteur PDF utilisant le moteur Pdfium (Chrome)
pub struct PdfExtractor {
    pdfium: Pdfium,
}

impl PdfExtractor {
    /// Crée un nouvel extracteur PDF
    pub fn new() -> Result<Self> {
        // Trouver le chemin de l'exécutable pour localiser la DLL
        let exe_path = std::env::current_exe().context("Impossible de déterminer le chemin de l'exécutable")?;
        let exe_dir = exe_path.parent().context("Impossible de déterminer le dossier de l'exécutable")?;
        let dll_path = exe_dir.join("pdfium.dll");

        // Essayer de charger depuis le dossier de l'exécutable, puis le dossier courant, puis le système
        let pdfium = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(exe_dir))
            .or_else(|_| Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./")))
            .or_else(|_| Pdfium::bind_to_system_library())
            .with_context(|| format!("Impossible de charger la bibliothèque Pdfium. Vérifié: {:?}, ./, et système.", dll_path))?;
        
        let pdfium = Pdfium::new(pdfium);
        Ok(Self { pdfium })
    }

    /// Extrait le texte d'un fichier PDF
    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<PdfExtraction> {
        let path_ref = path.as_ref();
        let document = self.pdfium
            .load_pdf_from_file(path_ref, None)
            .with_context(|| format!("Impossible d'ouvrir le PDF: {:?}", path_ref))?;

        let mut segments = Vec::new();
        
        for page_index in 0..document.pages().len() {
            let page = document.pages().get(page_index)
                .with_context(|| format!("Impossible d'accéder à la page {}", page_index))?;
            
            // Extraire le texte de la page
            let text = page.text()
                .with_context(|| format!("Impossible d'extraire le texte de la page {}", page_index))?
                .all()
                .trim()
                .to_string();
            
            if !text.is_empty() {
                segments.push(PdfSegment {
                    page: (page_index + 1) as u16,
                    text,
                    segment_type: "paragraph".to_string(),
                });
            }
        }

        Ok(PdfExtraction {
            path: path_ref.display().to_string(),
            segments,
        })
    }

    /// Extrait le texte de plusieurs PDFs
    pub fn extract_batch<P: AsRef<Path>>(&self, paths: &[P]) -> Vec<Result<PdfExtraction>> {
        paths.iter()
            .map(|path| self.extract(path))
            .collect()
    }
}

impl Default for PdfExtractor {
    fn default() -> Self {
        Self::new().expect("Impossible de créer l'extracteur PDF")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extractor_creation() {
        let extractor = PdfExtractor::new();
        assert!(extractor.is_ok());
    }
}

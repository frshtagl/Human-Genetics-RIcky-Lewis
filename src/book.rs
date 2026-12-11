use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct BookManifest {
    pub schema_version: u32,
    pub book: BookMetadata,
    #[serde(default)]
    pub sources: Vec<BookSource>,
    #[serde(default)]
    pub catalogue: Vec<CatalogueChapter>,
    #[serde(default)]
    pub sections: Vec<BookSection>,
    #[serde(default)]
    pub figures: Vec<BookFigure>,
    #[serde(default)]
    pub pages: Vec<BookPage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookMetadata {
    pub title: String,
    pub author: Option<String>,
    pub edition: Option<String>,
    pub publisher: Option<String>,
    pub publication_year: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookSource {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub chapter_number: Option<u32>,
    pub page_count: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookSection {
    pub id: String,
    pub source_id: String,
    pub title: String,
    pub number: Option<String>,
    pub start_page: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookFigure {
    pub id: String,
    pub number: String,
    pub caption: String,
    pub source_id: String,
    pub source_page: u32,
    pub printed_page: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookPage {
    pub id: String,
    pub source_id: String,
    pub source_type: String,
    pub source_page: u32,
    pub printed_page: Option<String>,
    pub section_id: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub image_width: Option<u32>,
    #[serde(default)]
    pub image_height: Option<u32>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub search_text: String,
}

impl BookManifest {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&contents)?)
    }

    pub fn page(&self, page_id: &str) -> Option<&BookPage> {
        self.pages.iter().find(|page| page.id == page_id)
    }

    pub fn section(&self, section_id: &str) -> Option<&BookSection> {
        self.sections.iter().find(|section| section.id == section_id)
    }

    pub fn source(&self, source_id: &str) -> Option<&BookSource> {
        self.sources.iter().find(|source| source.id == source_id)
    }

    pub fn image_path(&self, package_dir: impl AsRef<Path>, page: &BookPage) -> Option<PathBuf> {
        page.image
            .as_ref()
            .map(|image| package_dir.as_ref().join(image))
    }

    pub fn pages_for_source<'a>(
        &'a self,
        source_id: &'a str,
    ) -> impl Iterator<Item = &'a BookPage> {
        self.pages
            .iter()
            .filter(move |page| page.source_id == source_id)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogueChapter {
    pub number: u32,
    pub part_number: u32,
    pub part_title: String,
    pub title: String,
    pub printed_page_start: u32,
    #[serde(default)]
    pub sections: Vec<CatalogueSection>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogueSection {
    pub number: String,
    pub title: String,
    pub printed_page: u32,
}

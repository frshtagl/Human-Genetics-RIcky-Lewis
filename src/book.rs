use serde::Deserialize;
use std::fs;
use std::path::{Component, Path, PathBuf};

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
        let manifest: Self = serde_json::from_str(&contents)?;
        if manifest.schema_version != 1 {
            return Err(format!(
                "Unsupported local book manifest schema version {}; expected 1",
                manifest.schema_version
            )
            .into());
        }
        Ok(manifest)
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
        let relative_path = Path::new(page.image.as_deref()?);
        if relative_path.as_os_str().is_empty()
            || relative_path
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return None;
        }

        let package_root = package_dir.as_ref().canonicalize().ok()?;
        let image_path = package_root.join(relative_path).canonicalize().ok()?;
        if !image_path.starts_with(&package_root) || !image_path.is_file() {
            return None;
        }

        Some(image_path)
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


#[cfg(test)]
mod tests {
    use super::{BookManifest, BookMetadata, BookPage};

    fn temporary_package_directory(label: &str) -> std::path::PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "human-genetics-book-{label}-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temporary package directory");
        path
    }

    fn test_manifest() -> BookManifest {
        BookManifest {
            schema_version: 1,
            book: BookMetadata {
                title: "Test book".to_string(),
                author: None,
                edition: None,
                publisher: None,
                publication_year: None,
            },
            sources: Vec::new(),
            catalogue: Vec::new(),
            sections: Vec::new(),
            figures: Vec::new(),
            pages: Vec::new(),
        }
    }

    fn test_page(image: Option<String>) -> BookPage {
        BookPage {
            id: "page-1".to_string(),
            source_id: "chapter-1".to_string(),
            source_type: "chapter".to_string(),
            source_page: 1,
            printed_page: None,
            section_id: None,
            image,
            image_width: None,
            image_height: None,
            text: String::new(),
            search_text: String::new(),
        }
    }

    #[test]
    fn image_path_resolves_a_real_file_inside_the_package() {
        let directory = temporary_package_directory("safe-image");
        std::fs::create_dir_all(directory.join("pages")).expect("create pages directory");
        std::fs::write(directory.join("pages/page.webp"), b"image")
            .expect("write test image");

        let path = test_manifest()
            .image_path(&directory, &test_page(Some("pages/page.webp".to_string())))
            .expect("safe package image should resolve");
        assert!(path.is_file());
        assert!(path.starts_with(directory.canonicalize().expect("canonical package path")));

        std::fs::remove_dir_all(directory).expect("remove temporary package directory");
    }

    #[test]
    fn image_path_rejects_parent_traversal_and_absolute_paths() {
        let directory = temporary_package_directory("unsafe-image");
        let outside_path = directory
            .parent()
            .expect("temporary directory has a parent")
            .join(format!("human-genetics-outside-{}.webp", std::process::id()));
        std::fs::write(&outside_path, b"outside").expect("write outside file");

        let manifest = test_manifest();
        let traversal = test_page(Some("../outside.webp".to_string()));
        let absolute = test_page(Some(outside_path.to_string_lossy().into_owned()));

        assert!(manifest.image_path(&directory, &traversal).is_none());
        assert!(manifest.image_path(&directory, &absolute).is_none());

        std::fs::remove_file(outside_path).expect("remove outside file");
        std::fs::remove_dir_all(directory).expect("remove temporary package directory");
    }

    #[test]
    fn unsupported_local_manifest_versions_are_rejected() {
        let directory = temporary_package_directory("manifest-version");
        let manifest_path = directory.join("manifest.json");
        std::fs::write(
            &manifest_path,
            r#"{"schema_version":2,"book":{"title":"Test book"}}"#,
        )
        .expect("write unsupported manifest");
        assert!(BookManifest::load(&manifest_path).is_err());

        std::fs::remove_dir_all(directory).expect("remove temporary package directory");
    }
}

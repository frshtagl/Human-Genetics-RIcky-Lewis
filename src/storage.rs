use crate::book::BookManifest;
use rusqlite::{params, Connection, OptionalExtension, Result};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page_id: String,
    pub source_id: String,
    pub source_page: u32,
    pub printed_page: Option<String>,
    pub section_title: Option<String>,
    pub excerpt: String,
}

#[derive(Debug, Clone)]
pub struct StudyDocument {
    pub id: String,
    pub chapter_number: u32,
    pub chapter_title: String,
    pub section_title: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct StudySearchHit {
    pub id: String,
    pub chapter_number: u32,
    pub chapter_title: String,
    pub section_title: String,
    pub excerpt: String,
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub page_id: String,
    pub note: Option<String>,
    pub created_at: i64,
}

pub struct LocalStore {
    connection: Connection,
}

impl LocalStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    pub fn in_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(connection: Connection) -> Result<Self> {
        connection.execute_batch(
            "
            PRAGMA foreign_keys = ON;

            CREATE VIRTUAL TABLE IF NOT EXISTS page_search USING fts5(
                page_id UNINDEXED,
                source_id UNINDEXED,
                source_page UNINDEXED,
                printed_page UNINDEXED,
                section_title,
                content,
                tokenize = 'unicode61 remove_diacritics 2'
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS study_search USING fts5(
                id UNINDEXED,
                chapter_number UNINDEXED,
                chapter_title,
                section_title,
                content,
                tokenize = 'unicode61 remove_diacritics 2'
            );

            CREATE TABLE IF NOT EXISTS bookmarks (
                page_id TEXT PRIMARY KEY NOT NULL,
                note TEXT,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS reading_position (
                source_id TEXT PRIMARY KEY NOT NULL,
                page_id TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS preferences (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(Self { connection })
    }

    pub fn preference(&self, key: &str) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT value FROM preferences WHERE key = ?1",
                [key],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        self.connection.execute(
            "INSERT INTO preferences (key, value)
             VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn rebuild_search_index(&mut self, manifest: &BookManifest) -> Result<()> {
        let section_titles: std::collections::HashMap<&str, &str> = manifest
            .sections
            .iter()
            .map(|section| (section.id.as_str(), section.title.as_str()))
            .collect();

        let transaction = self.connection.transaction()?;
        transaction.execute("DELETE FROM page_search", [])?;

        {
            let mut insert = transaction.prepare(
                "INSERT INTO page_search
                 (page_id, source_id, source_page, printed_page, section_title, content)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;

            for page in &manifest.pages {
                let section_title = page
                    .section_id
                    .as_deref()
                    .and_then(|id| section_titles.get(id).copied())
                    .unwrap_or("");

                let searchable = if page.search_text.is_empty() {
                    &page.text
                } else {
                    &page.search_text
                };

                insert.execute(params![
                    page.id,
                    page.source_id,
                    page.source_page,
                    page.printed_page,
                    section_title,
                    searchable
                ])?;
            }
        }

        transaction.commit()
    }

    pub fn rebuild_study_index(&mut self, documents: &[StudyDocument]) -> Result<()> {
        let transaction = self.connection.transaction()?;
        transaction.execute("DELETE FROM study_search", [])?;

        {
            let mut insert = transaction.prepare(
                "INSERT INTO study_search
                 (id, chapter_number, chapter_title, section_title, content)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;

            for document in documents {
                insert.execute(params![
                    document.id,
                    document.chapter_number,
                    document.chapter_title,
                    document.section_title,
                    document.content
                ])?;
            }
        }

        transaction.commit()
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let Some(fts_query) = make_fts_query(query) else {
            return Ok(Vec::new());
        };

        let mut statement = self.connection.prepare(
            "SELECT
                page_id,
                source_id,
                CAST(source_page AS INTEGER),
                printed_page,
                section_title,
                snippet(page_search, 5, '[', ']', ' … ', 18)
             FROM page_search
             WHERE page_search MATCH ?1
             ORDER BY bm25(page_search)
             LIMIT ?2",
        )?;

        let rows = statement.query_map(params![fts_query, limit.max(1) as i64], |row| {
            Ok(SearchHit {
                page_id: row.get(0)?,
                source_id: row.get(1)?,
                source_page: row.get(2)?,
                printed_page: row.get(3)?,
                section_title: row.get(4)?,
                excerpt: row.get(5)?,
            })
        })?;

        rows.collect()
    }

    pub fn search_study(&self, query: &str, limit: usize) -> Result<Vec<StudySearchHit>> {
        let Some(fts_query) = make_fts_query(query) else {
            return Ok(Vec::new());
        };

        let mut statement = self.connection.prepare(
            "SELECT
                id,
                CAST(chapter_number AS INTEGER),
                chapter_title,
                section_title,
                snippet(study_search, 4, '[', ']', ' … ', 22)
             FROM study_search
             WHERE study_search MATCH ?1
             ORDER BY bm25(study_search)
             LIMIT ?2",
        )?;

        let rows = statement.query_map(params![fts_query, limit.max(1) as i64], |row| {
            Ok(StudySearchHit {
                id: row.get(0)?,
                chapter_number: row.get(1)?,
                chapter_title: row.get(2)?,
                section_title: row.get(3)?,
                excerpt: row.get(4)?,
            })
        })?;

        rows.collect()
    }

    pub fn save_reading_position(&self, source_id: &str, page_id: &str) -> Result<()> {
        self.connection.execute(
            "INSERT INTO reading_position (source_id, page_id, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(source_id) DO UPDATE SET
                page_id = excluded.page_id,
                updated_at = excluded.updated_at",
            params![source_id, page_id, now_unix()],
        )?;
        Ok(())
    }

    pub fn reading_position(&self, source_id: &str) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT page_id FROM reading_position WHERE source_id = ?1",
                [source_id],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn last_reading_position(&self) -> Result<Option<(String, String)>> {
        self.connection
            .query_row(
                "SELECT source_id, page_id
                 FROM reading_position
                 ORDER BY updated_at DESC
                 LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
    }

    pub fn add_bookmark(&self, page_id: &str, note: Option<&str>) -> Result<()> {
        self.connection.execute(
            "INSERT INTO bookmarks (page_id, note, created_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(page_id) DO UPDATE SET
                note = excluded.note,
                created_at = excluded.created_at",
            params![page_id, note, now_unix()],
        )?;
        Ok(())
    }

    pub fn remove_bookmark(&self, page_id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM bookmarks WHERE page_id = ?1", [page_id])?;
        Ok(())
    }

    pub fn bookmarks(&self) -> Result<Vec<Bookmark>> {
        let mut statement = self.connection.prepare(
            "SELECT page_id, note, created_at FROM bookmarks ORDER BY created_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Bookmark {
                page_id: row.get(0)?,
                note: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect()
    }
}

fn make_fts_query(query: &str) -> Option<String> {
    let terms: Vec<String> = query
        .split(|character: char| !character.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{}\"*", term.replace('"', "\"\"")))
        .collect();

    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" AND "))
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as i64
}

#[cfg(test)]
mod tests {
    use super::{make_fts_query, LocalStore, StudyDocument};

    #[test]
    fn query_builder_handles_genetics_terms() {
        assert_eq!(
            make_fts_query("Hardy-Weinberg equilibrium"),
            Some("\"Hardy\"* AND \"Weinberg\"* AND \"equilibrium\"*".to_string())
        );
        assert_eq!(make_fts_query("   "), None);
    }

    #[test]
    fn fts5_finds_a_page_and_keeps_its_location() {
        let store = LocalStore::in_memory().expect("in-memory database");
        store
            .connection
            .execute(
                "INSERT INTO page_search
                 (page_id, source_id, source_page, printed_page, section_title, content)
                 VALUES ('chapter-01-p0005', 'chapter-01', 5, '5', 'Levels of Genetics',
                         'The CFTR protein regulates the movement of chloride ions.')",
                [],
            )
            .expect("insert search page");

        let hits = store.search("CFTR", 5).expect("search index");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].page_id, "chapter-01-p0005");
        assert_eq!(hits[0].source_page, 5);
        assert!(hits[0].excerpt.contains("[CFTR]"));
    }

    #[test]
    fn study_notes_are_searchable() {
        let mut store = LocalStore::in_memory().expect("in-memory database");
        store
            .rebuild_study_index(&[StudyDocument {
                id: "study-ch01".into(),
                chapter_number: 1,
                chapter_title: "The Information in a Human Genome".into(),
                section_title: "DNA and gene expression".into(),
                content: "Transcription makes RNA and translation builds a protein.".into(),
            }])
            .expect("build study index");

        let hits = store.search_study("transcription", 5).expect("study search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "study-ch01");
        assert!(hits[0].excerpt.contains("[Transcription]"));
    }

    #[test]
    fn bookmarks_can_be_saved_updated_and_removed() {
        let store = LocalStore::in_memory().expect("in-memory database");
        store
            .add_bookmark("study-ch01", Some("High-yield study chapter"))
            .expect("save bookmark");

        let saved = store.bookmarks().expect("read saved bookmark");
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].page_id, "study-ch01");
        assert_eq!(saved[0].note.as_deref(), Some("High-yield study chapter"));

        store
            .add_bookmark("study-ch01", Some("Updated note"))
            .expect("update existing bookmark");
        let updated = store.bookmarks().expect("read updated bookmark");
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].note.as_deref(), Some("Updated note"));

        store
            .remove_bookmark("study-ch01")
            .expect("remove bookmark");
        assert!(store.bookmarks().expect("read empty bookmarks").is_empty());
    }

    #[test]
    fn ui_preferences_persist_and_update() {
        let store = LocalStore::in_memory().expect("in-memory database");
        assert_eq!(store.preference("dark_mode").unwrap(), None);
        store.set_preference("dark_mode", "true").unwrap();
        store.set_preference("reading_font_size", "19").unwrap();
        assert_eq!(store.preference("dark_mode").unwrap().as_deref(), Some("true"));
        assert_eq!(store.preference("reading_font_size").unwrap().as_deref(), Some("19"));
        store.set_preference("dark_mode", "false").unwrap();
        assert_eq!(store.preference("dark_mode").unwrap().as_deref(), Some("false"));
    }

    #[test]
    fn latest_reading_position_can_be_resumed() {
        let store = LocalStore::in_memory().expect("in-memory database");
        store
            .save_reading_position("chapter-01", "chapter-01-p0004")
            .expect("save first page");
        store
            .save_reading_position("chapter-02", "chapter-02-p0008")
            .expect("save second source");

        let latest = store
            .last_reading_position()
            .expect("query latest position")
            .expect("a reading position exists");
        assert_eq!(latest.0, "chapter-02");
        assert_eq!(latest.1, "chapter-02-p0008");
    }
}

use crate::storage::StudyDocument;

#[derive(Debug, Clone)]
pub struct StudyChapter {
    pub id: &'static str,
    pub number: u32,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub body: &'static str,
}

pub fn chapters() -> Vec<StudyChapter> {
    vec![
        StudyChapter {
            id: "study-ch01",
            number: 1,
            title: "The Information in a Human Genome",
            subtitle: "DNA, genes, variation, genomics and the uses of genetic information",
            body: include_str!("../content/chapter-01.txt"),
        },
        StudyChapter {
            id: "study-ch02",
            number: 2,
            title: "Cells",
            subtitle: "Cell structure, organelles, division, stem cells and the microbiome",
            body: include_str!("../content/chapter-02.txt"),
        },
        StudyChapter {
            id: "study-ch03",
            number: 3,
            title: "Meiosis, Development and Aging",
            subtitle: "Gametes, inheritance, prenatal development and the biology of aging",
            body: include_str!("../content/chapter-03.txt"),
        },
    ]
}

pub fn search_documents(chapters: &[StudyChapter]) -> Vec<StudyDocument> {
    chapters
        .iter()
        .map(|chapter| StudyDocument {
            id: chapter.id.to_string(),
            chapter_number: chapter.number,
            chapter_title: chapter.title.to_string(),
            section_title: chapter.subtitle.to_string(),
            content: format!("{}\n{}", chapter.subtitle, chapter.body),
        })
        .collect()
}

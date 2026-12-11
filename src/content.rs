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
        StudyChapter {
            id: "study-ch04",
            number: 4,
            title: "Single-Gene Inheritance",
            subtitle: "Mendelian segregation, probability, pedigrees, recurrence risk and molecular mechanisms",
            body: include_str!("../content/chapter-04.txt"),
        },
        StudyChapter {
            id: "study-ch05",
            number: 5,
            title: "Beyond Mendel's Laws",
            subtitle: "Gene interactions, penetrance, mitochondrial inheritance, heteroplasmy and linkage",
            body: include_str!("../content/chapter-05.txt"),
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


#[cfg(test)]
mod tests {
    use super::chapters;

    #[test]
    fn supplied_study_chapters_are_embedded_in_book_order() {
        let chapters = chapters();
        let numbers: Vec<u32> = chapters.iter().map(|chapter| chapter.number).collect();
        assert_eq!(numbers, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn chapter_four_covers_single_gene_inheritance_and_risk_reasoning() {
        let chapter = chapters()
            .into_iter()
            .find(|chapter| chapter.number == 4)
            .expect("Chapter 4 is embedded");

        assert!(chapter.body.contains("HAPLOINSUFFICIENCY"));
        assert!(chapter.body.contains("GERMLINE MOSAICISM"));
        assert!(chapter.body.contains("MCQ SELF-TEST"));
        assert!(chapter.body.contains("2/3"));
    }

    #[test]
    fn chapter_five_contains_advanced_genetics_topics_and_revision() {
        let chapter = chapters()
            .into_iter()
            .find(|chapter| chapter.number == 5)
            .expect("Chapter 5 is embedded");

        assert!(chapter.body.contains("MITOCHONDRIAL BOTTLENECK"));
        assert!(chapter.body.contains("LINKAGE DISEQUILIBRIUM"));
        assert!(chapter.body.contains("MCQ SELF-TEST"));
        assert!(chapter.body.contains("LOD score"));
    }
}

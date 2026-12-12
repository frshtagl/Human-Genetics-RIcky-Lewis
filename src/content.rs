use crate::storage::StudyDocument;

#[derive(Debug, Clone)]
pub struct StudyChapter {
    pub id: &'static str,
    pub number: u32,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub body: &'static str,
}

#[derive(Debug, Clone)]
pub struct MindMap { pub chapter_number: u32, pub title: String, pub diagram: String, }\n\n#[derive(Debug, Clone)]\npub struct OneLiner {
    pub chapter_number: u32,
    pub chapter_title: String,
    pub topic: String,
    pub text: String,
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
            id: "study-ch05",
            number: 5,
            title: "Beyond Mendel's Laws",
            subtitle: "Gene interactions, penetrance, mitochondrial inheritance, heteroplasmy and linkage",
            body: include_str!("../content/chapter-05.txt"),
        },
        StudyChapter { id: "study-ch10", number: 10, title: "Gene Action: From DNA to Protein", subtitle: "Genetic code, transcription, RNA processing, translation and protein function", body: include_str!("../content/chapter-10.txt") },
        StudyChapter { id: "study-ch11", number: 11, title: "Gene Expression and Epigenetics", subtitle: "Chromatin, regulation, imprinting, X-inactivation and noncoding RNA", body: include_str!("../content/chapter-11.txt") },
        StudyChapter { id: "study-ch12", number: 12, title: "Gene Mutation", subtitle: "DNA damage, repair, variants, phenotype and cancer evolution", body: include_str!("../content/chapter-12.txt") },
        StudyChapter { id: "study-ch13", number: 13, title: "Chromosomes", subtitle: "Chromosome architecture, division, rearrangements, aneuploidy and testing", body: include_str!("../content/chapter-13.txt") },
    ]
}

pub fn one_liners() -> Vec<OneLiner> {
    include_str!("../content/one-liners.txt")
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.splitn(4, '|');
            Some(OneLiner {
                chapter_number: fields.next()?.parse().ok()?,
                chapter_title: fields.next()?.trim().to_string(),
                topic: fields.next()?.trim().to_string(),
                text: fields.next()?.trim().to_string(),
            })
        })
        .collect()
}

pub fn mind_maps() -> Vec<MindMap> { vec![(10,"DNA to protein","DNA → transcription → RNA processing → translation → folded protein"),(11,"Epigenetic regulation","chromatin → transcription factors → expression → cell identity"),(12,"Mutation and repair","damage → repair pathway → variant → phenotype"),(13,"Chromosome change","number / structure → dosage → phenotype")].into_iter().map(|(n,t,d)| MindMap { chapter_number:n, title:t.to_string(), diagram:d.to_string() }).collect() }\n\npub fn search_documents(chapters: &[StudyChapter]) -> Vec<StudyDocument> {
    let one_liners = one_liners();
    chapters
        .iter()
        .map(|chapter| {
            let quick_facts = one_liners
                .iter()
                .filter(|line| line.chapter_number == chapter.number)
                .map(|line| format!("{}: {}", line.topic, line.text))
                .collect::<Vec<_>>()
                .join("\n");

            StudyDocument {
                id: chapter.id.to_string(),
                chapter_number: chapter.number,
                chapter_title: chapter.title.to_string(),
                section_title: chapter.subtitle.to_string(),
                content: format!("{}\n{}\n{}", chapter.subtitle, chapter.body, quick_facts),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{chapters, one_liners, search_documents};

    #[test]
    fn supplied_study_chapters_are_embedded_in_book_order() {
        let chapters = chapters();
        let numbers: Vec<u32> = chapters.iter().map(|chapter| chapter.number).collect();
        assert_eq!(numbers, vec![1, 2, 3, 5, 10, 11, 12, 13]);
        assert!(chapters.iter().all(|chapter| !chapter.body.trim().is_empty()));
    }

    #[test]
    fn one_liners_cover_every_supplied_chapter_with_depth() {
        let lines = one_liners();
        let mut counts = std::collections::BTreeMap::<u32, usize>::new();
        for line in &lines {
            *counts.entry(line.chapter_number).or_default() += 1;
            assert!(!line.chapter_title.is_empty());
            assert!(!line.topic.is_empty());
            assert!(!line.text.is_empty());
        }
        assert_eq!(
            counts.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13]
        );
        assert!(counts.values().all(|count| *count >= 15));
    }

    #[test]
    fn one_liners_are_included_in_the_study_search_index() {
        let chapters = chapters();
        let documents = search_documents(&chapters);
        let chapter_two = documents.iter().find(|doc| doc.chapter_number == 2).unwrap();
        assert!(chapter_two.content.contains("Stem-cell potency"));
    }
}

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
pub struct OneLiner {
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
            subtitle: "DNA chemistry, genome architecture, gene expression, variation, applications and genomics",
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
        StudyChapter {
            id: "study-ch06",
            number: 6,
            title: "Matters of Sex",
            subtitle: "Sex development, sex-linked inheritance, X inactivation and genomic imprinting",
            body: include_str!("../content/chapter-06.txt"),
        },
        StudyChapter {
            id: "study-ch07",
            number: 7,
            title: "Complex Traits",
            subtitle: "Gene–environment interplay, polygenic traits, heritability, GWAS and body weight",
            body: include_str!("../content/chapter-07.txt"),
        },
        StudyChapter {
            id: "study-ch08",
            number: 8,
            title: "Genetics of Behavior",
            subtitle: "Neurogenetics, sleep, intelligence, addiction, mood disorders, schizophrenia and autism",
            body: include_str!("../content/chapter-08.txt"),
        },
        StudyChapter {
            id: "study-ch09",
            number: 9,
            title: "DNA Structure and Replication",
            subtitle: "Genetic material, DNA structure, replication, PCR and sequencing",
            body: include_str!("../content/chapter-09.txt"),
        },
        StudyChapter {
            id: "study-ch10",
            number: 10,
            title: "Gene Action: From DNA to Protein",
            subtitle: "Proteins, transcription, translation and protein folding",
            body: include_str!("../content/chapter-10.txt"),
        },
        StudyChapter {
            id: "study-ch11",
            number: 11,
            title: "Gene Expression and Epigenetics",
            subtitle: "Gene regulation, DNA methylation, chromatin, RNA processing and noncoding DNA",
            body: include_str!("../content/chapter-11.txt"),
        },
        StudyChapter {
            id: "study-ch12",
            number: 12,
            title: "Gene Mutation",
            subtitle: "Variant classes, mutation causes, position effects and DNA repair",
            body: include_str!("../content/chapter-12.txt"),
        },
        StudyChapter {
            id: "study-ch13",
            number: 13,
            title: "Chromosomes",
            subtitle: "Chromosome structure, detection, abnormalities and uniparental disomy",
            body: include_str!("../content/chapter-13.txt"),
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizQuestion {
    pub chapter_number: u32,
    pub chapter_title: String,
    pub question_number: usize,
    /// Legacy display text, retaining the original A–D choices.
    pub question: String,
    /// Clean question stem for the interactive quiz UI.
    pub stem: String,
    pub options: [String; 4],
    /// Zero-based index into options (A=0, B=1, C=2, D=3).
    pub correct_option: usize,
    pub explanation: String,
    /// Backwards-compatible answer label and explanation for the existing reveal UI.
    pub answer: String,
}

#[derive(Debug)]
struct PendingQuizQuestion {
    number: usize,
    stem: String,
    legacy_question: Option<String>,
    options: [String; 4],
    correct_option: Option<usize>,
    explanation: String,
}

fn parse_numbered_line(line: &str) -> Option<(usize, &str)> {
    let (number, rest) = line.split_once(". ")?;
    let number = number.parse::<usize>().ok()?;
    Some((number, rest.trim()))
}

fn parse_option_line(line: &str) -> Option<(usize, String)> {
    let bytes = line.as_bytes();
    if bytes.len() < 3 || bytes[1] != b'.' || !bytes[2].is_ascii_whitespace() {
        return None;
    }
    let index = match bytes[0] {
        b'A' => 0,
        b'B' => 1,
        b'C' => 2,
        b'D' => 3,
        _ => return None,
    };
    Some((index, line[3..].trim().to_string()))
}

fn parse_inline_options(text: &str) -> Option<(String, [String; 4])> {
    let letters = ['A', 'B', 'C', 'D'];
    let mut markers = Vec::with_capacity(4);

    for letter in letters {
        let token = format!("{letter}.");
        let position = text
            .match_indices(&token)
            .find(|(index, _)| {
                *index == 0
                    || text[..*index]
                        .chars()
                        .last()
                        .map(|character| character.is_whitespace())
                        .unwrap_or(true)
            })?
            .0;
        markers.push(position);
    }

    if markers.windows(2).any(|pair| pair[0] >= pair[1]) {
        return None;
    }

    let stem = text[..markers[0]].trim().to_string();
    let options = std::array::from_fn(|index| {
        let start = markers[index] + 2;
        let end = if index + 1 < markers.len() {
            markers[index + 1]
        } else {
            text.len()
        };
        text[start..end].trim().to_string()
    });

    if stem.is_empty() || options.iter().any(|option| option.is_empty()) {
        return None;
    }

    Some((stem, options))
}

fn parse_letter_explanation(value: &str) -> Option<(usize, String)> {
    let value = value.trim();
    let letter = value.chars().next()?;
    let index = match letter {
        'A' => 0,
        'B' => 1,
        'C' => 2,
        'D' => 3,
        _ => return None,
    };
    let remainder = value[letter.len_utf8()..].trim_start();
    let explanation = remainder.strip_prefix('.')?.trim().to_string();
    if explanation.is_empty() {
        return None;
    }
    Some((index, explanation))
}

/// Parse every existing MCQ format across Chapters 1–13.
///
/// Supported source layouts:
/// - separate A–D option lines with an inline Answer line (Chapters 1, 4 and 5);
/// - separate A–D option lines followed by a numbered answer key (Chapters 6–9);
/// - inline A–D choices with an inline Answer line (Chapters 10–13).
///
/// Chapters 2 and 3 retain their short-answer self-tests alongside separate MCQ sections.
pub fn all_quiz_questions() -> Vec<QuizQuestion> {
    let mut parsed_questions = Vec::new();

    for chapter in chapters() {
        let mut in_mcq = false;
        let mut in_answer_key = false;
        let mut ignore_quick_answer_list = false;
        let mut pending = Vec::<PendingQuizQuestion>::new();

        for raw_line in chapter.body.lines() {
            let line = raw_line.trim();

            if line == "MCQ SELF-TEST" {
                in_mcq = true;
                continue;
            }
            if in_mcq && line == "GLOSSARY" {
                break;
            }
            if !in_mcq || line.is_empty() {
                continue;
            }

            if line == "ANSWER KEY WITH EXPLANATIONS" {
                in_answer_key = true;
                ignore_quick_answer_list = false;
                continue;
            }
            if line == "ANSWER KEY QUICK LIST" {
                in_answer_key = true;
                ignore_quick_answer_list = true;
                continue;
            }

            if in_answer_key {
                if ignore_quick_answer_list {
                    continue;
                }
                if let Some((number, answer)) = parse_numbered_line(line) {
                    if let Some((correct_option, explanation)) =
                        parse_letter_explanation(answer)
                    {
                        if let Some(question) =
                            pending.iter_mut().find(|question| question.number == number)
                        {
                            question.correct_option = Some(correct_option);
                            question.explanation = explanation;
                        }
                    }
                }
                continue;
            }

            if let Some(answer) = line.strip_prefix("Answer:") {
                if let Some(question) = pending.last_mut() {
                    if let Some((correct_option, explanation)) =
                        parse_letter_explanation(answer)
                    {
                        question.correct_option = Some(correct_option);
                        question.explanation = explanation;
                    }
                }
                continue;
            }

            if let Some((number, question_text)) = parse_numbered_line(line) {
                let inline = parse_inline_options(question_text);
                let (stem, options, legacy_question) = match inline {
                    Some((stem, options)) => {
                        (stem, options, Some(question_text.to_string()))
                    }
                    None => (
                        question_text.to_string(),
                        std::array::from_fn(|_| String::new()),
                        None,
                    ),
                };
                pending.push(PendingQuizQuestion {
                    number,
                    stem,
                    legacy_question,
                    options,
                    correct_option: None,
                    explanation: String::new(),
                });
                continue;
            }

            if let Some((option_index, option_text)) = parse_option_line(line) {
                if let Some(question) = pending.last_mut() {
                    question.options[option_index] = option_text;
                }
            }
        }

        for question in pending {
            if question.options.iter().any(|option| option.trim().is_empty()) {
                continue;
            }
            let Some(correct_option) = question.correct_option else {
                continue;
            };
            if question.explanation.trim().is_empty() {
                continue;
            }

            let legacy_question = question.legacy_question.unwrap_or_else(|| {
                format!(
                    "{}\nA. {}\nB. {}\nC. {}\nD. {}",
                    question.stem,
                    question.options[0],
                    question.options[1],
                    question.options[2],
                    question.options[3]
                )
            });
            let answer_letter = ['A', 'B', 'C', 'D'][correct_option];

            parsed_questions.push(QuizQuestion {
                chapter_number: chapter.number,
                chapter_title: chapter.title.to_string(),
                question_number: question.number,
                question: legacy_question,
                stem: question.stem,
                options: question.options,
                correct_option,
                answer: format!("{answer_letter}. {}", question.explanation),
                explanation: question.explanation,
            });
        }
    }

    parsed_questions
}

/// Keep the existing Quiz screen scoped to Chapters 10–13 until its new
/// chapter filter and per-question answer-selection UI are wired.
pub fn quiz_questions() -> Vec<QuizQuestion> {
    all_quiz_questions()
        .into_iter()
        .filter(|question| question.chapter_number >= 10)
        .collect()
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

pub fn search_documents(chapters: &[StudyChapter]) -> Vec<StudyDocument> {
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



#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentBlock {
    /// 0 paragraph, 2 major heading, 3 section heading, 4 subsection heading,
    /// 5 bullet, 6 numbered or lettered list item, 7 table header, 8 table row.
    pub kind: i32,
    pub text: String,
    pub detail: String,
}

fn numbered_heading_depth(line: &str) -> Option<usize> {
    let token = line.split_whitespace().next()?;
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2
        || parts.iter().any(|part| {
            part.is_empty() || !part.chars().all(|character| character.is_ascii_digit())
        })
    {
        return None;
    }
    Some(parts.len())
}

fn is_major_heading(line: &str) -> bool {
    [
        "CHAPTER PURPOSE",
        "CHAPTER SNAPSHOT",
        "LEARNING OUTCOMES",
        "LEARNING OBJECTIVES",
        "CHAPTER MAP",
        "CHAPTER STRUCTURE",
        "HIGH-YIELD FACTS",
        "COMMON EXAM",
        "SELF-TEST",
        "SHORT-ANSWER QUESTIONS",
        "MCQ SELF-TEST",
        "ANSWER KEY",
        "GLOSSARY",
        "SELECTED REFERENCES",
        "FURTHER READING",
        "EDITORIAL",
        "RESEARCH AND ACCURACY NOTES",
        "WORKED APPLICATIONS",
        "WORKED PROBLEMS",
        "ACTIVE RECALL",
        "CASE-BASED REASONING",
        "HOW TO USE THIS CHAPTER",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn is_all_caps_heading(line: &str) -> bool {
    let letters = line.chars().filter(|character| character.is_ascii_alphabetic()).count();
    letters >= 3
        && line.len() <= 110
        && line == line.to_uppercase()
        && !line.ends_with('.')
        && !line.starts_with("A =")
        && !line.starts_with("B =")
}

fn table_row_cells(line: &str) -> Option<Vec<String>> {
    if !line.starts_with('|') || !line.ends_with('|') { return None; }
    let cells: Vec<String> = line.trim_matches('|').split('|').map(|cell| cell.trim().to_string()).collect();
    (cells.len() >= 2).then_some(cells)
}

fn is_table_separator(line: &str) -> bool {
    table_row_cells(line).is_some_and(|cells| cells.iter().all(|cell| {
        cell.contains('-') && cell.chars().all(|ch| matches!(ch, '-' | ':' | ' ' | '\t'))
    }))
}

pub fn format_study_body(body: &str) -> Vec<ContentBlock> {
    let mut blocks = Vec::new();
    let mut paragraph = String::new();
    let mut paragraph_break = false;
    let mut last_list_kind: Option<i32> = None;
    let mut table_active = false;

    for raw_line in body.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if !paragraph.is_empty() { paragraph_break = true; }
            table_active = false;
            last_list_kind = None;
            continue;
        }
        if is_table_separator(line) {
            if !paragraph.is_empty() {
                blocks.push(ContentBlock { kind: 0, text: std::mem::take(&mut paragraph), detail: String::new() });
            }
            paragraph_break = false;
            table_active = true;
            last_list_kind = None;
            continue;
        }
        if let Some(cells) = table_row_cells(line) {
            if !paragraph.is_empty() {
                blocks.push(ContentBlock { kind: 0, text: std::mem::take(&mut paragraph), detail: String::new() });
            }
            let mut cells = cells.into_iter();
            let text = cells.next().unwrap_or_default();
            let detail = cells.collect::<Vec<_>>().join(" · ");
            blocks.push(ContentBlock { kind: if table_active { 8 } else { 7 }, text, detail });
            paragraph_break = false;
            table_active = true;
            last_list_kind = None;
            continue;
        }
        table_active = false;
        let is_chapter_title = line.strip_prefix("CHAPTER ").and_then(|rest| rest.chars().next())
            .is_some_and(|first| first.is_ascii_digit()) && line.contains('—');
        let is_metadata = line.to_uppercase().contains("ORIGINAL EXPLANATIONS") && line.contains('|');
        if line == "HUMAN GENETICS READER" || is_chapter_title
            || line.contains("HIGH-YIELD STUDY NOTES") || is_metadata { continue; }

        let kind = if line.starts_with("PART ") || is_major_heading(line) { 2 }
        else if let Some(depth) = numbered_heading_depth(line) {
            if depth == 2 { 3 } else { 4 }
        } else if line.starts_with("REVIEW ") || line.starts_with("PROBLEM ") { 3 }
        else if is_all_caps_heading(line) { 4 }
        else if line.starts_with('•') || line.starts_with("- ") || line.starts_with("– ") { 5 }
        else if line.split_once(". ").is_some_and(|(prefix, _)| !prefix.is_empty()
            && prefix.chars().all(|ch| ch.is_ascii_digit()))
            || line.split_once(". ").is_some_and(|(prefix, _)| prefix.len() == 1
                && prefix.chars().all(|ch| ch.is_ascii_uppercase())) { 6 }
        else { 0 };

        let text = if kind == 5 {
            line.trim_start_matches(|ch| matches!(ch, '•' | '-' | '–')).trim().to_string()
        } else { line.to_string() };

        if kind == 0 {
            last_list_kind = None;
            if !paragraph.is_empty() {
                if paragraph_break { paragraph.push_str("\n\n"); } else { paragraph.push(' '); }
            }
            paragraph.push_str(&text);
            paragraph_break = false;
            continue;
        }
        if !paragraph.is_empty() {
            blocks.push(ContentBlock { kind: 0, text: std::mem::take(&mut paragraph), detail: String::new() });
        }
        paragraph_break = false;
        if kind == 5 || kind == 6 {
            if last_list_kind == Some(kind) {
                if let Some(previous) = blocks.last_mut() {
                    previous.text.push('\n');
                    if kind == 5 { previous.text.push_str("• "); }
                    previous.text.push_str(&text);
                }
            } else {
                blocks.push(ContentBlock { kind, text, detail: String::new() });
                last_list_kind = Some(kind);
            }
        } else {
            blocks.push(ContentBlock { kind, text, detail: String::new() });
            last_list_kind = None;
        }
    }
    if !paragraph.is_empty() {
        blocks.push(ContentBlock { kind: 0, text: paragraph, detail: String::new() });
    }
    blocks
}

#[cfg(test)]
mod tests {
    #[test]
    fn formatter_recognizes_sections_subsections_and_lists() {
        let blocks = super::format_study_body(
            "HUMAN GENETICS READER\nCHAPTER 2 — CELLS\nPART I — CELL BIOLOGY\n2.1 CELL STRUCTURE\n2.1.1 The plasma membrane\nA selectively permeable barrier.\n• Lipid bilayer\n1. First item\n",
        );
        let kinds: Vec<i32> = blocks.iter().map(|block| block.kind).collect();
        assert_eq!(kinds, vec![2, 3, 4, 0, 5, 6]);
        assert_eq!(blocks[2].text, "2.1.1 The plasma membrane");
    }

    #[test]
    fn formatter_groups_paragraphs_and_list_items_to_keep_the_reader_lightweight() {
        let blocks = super::format_study_body(
            "CHAPTER 2 — CELLS\n2.1 CELL STRUCTURE\nFirst paragraph.\n\nSecond paragraph.\n• First item\n• Second item\n",
        );
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[1].text, "First paragraph.\n\nSecond paragraph.");
        assert_eq!(blocks[2].text, "First item\n• Second item");
    }

    #[test]
    fn formatter_hides_duplicate_masthead_and_chapter_title() {
        let blocks = super::format_study_body(
            "HUMAN GENETICS READER\nCHAPTER 3 — MEIOSIS\nHIGH-YIELD STUDY NOTES | ORIGINAL EXPLANATIONS\nCHAPTER SNAPSHOT\nA concise overview.\n",
        );
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].text, "CHAPTER SNAPSHOT");
        assert_eq!(blocks[1].text, "A concise overview.");

        let chapter_map = super::format_study_body(
            "CHAPTER 1 — GENOME\nCHAPTER MAP — THE CENTRAL IDEA\nThe chapter map remains visible.\n",
        );
        assert_eq!(chapter_map[0].text, "CHAPTER MAP — THE CENTRAL IDEA");
    }

    #[test]
    fn chapters_two_and_three_have_explicit_subsection_hierarchies() {
        let chapters = super::chapters();
        let chapter_one = chapters.iter().find(|chapter| chapter.number == 1).unwrap();
        let chapter_two = chapters.iter().find(|chapter| chapter.number == 2).unwrap();
        let chapter_three = chapters.iter().find(|chapter| chapter.number == 3).unwrap();
        let chapter_four = chapters.iter().find(|chapter| chapter.number == 4).unwrap();
        let chapter_five = chapters.iter().find(|chapter| chapter.number == 5).unwrap();

        for heading in ["1.1.1", "1.4.4"] {
            assert!(chapter_one.body.contains(heading), "Chapter 1 missing {heading}");
        }
        for heading in ["2.1.1", "2.4.5", "2.6.3", "2.8.20", "2.9.3", "2.10.15"] {
            assert!(chapter_two.body.contains(heading), "Chapter 2 missing {heading}");
        }
        assert!(chapter_two.body.contains("| Totipotent |"), "Chapter 2 is missing the stem-cell potency table");
        for topic in [
            "nuclear lamina",
            "signal-recognition particle",
            "mannose-6-phosphate",
            "9+2 axoneme",
            "primary cilia",
            "channelopathies",
            "mitophagy",
            "Chapter 13 is the dedicated guide",
        ] {
            assert!(chapter_two.body.to_lowercase().contains(&topic.to_lowercase()), "Chapter 2 is missing: {topic}");
        }
        let chapter_thirteen = chapters.iter().find(|chapter| chapter.number == 13).unwrap();
        assert!(chapter_thirteen.body.contains("Complementary laboratory methods"), "Chapter 13 must retain the detailed cytogenetic methods guide");
        for heading in ["3.1.1", "3.2.2", "3.4.4", "3.5.3", "3.6.4", "3.7.4", "3.8.4", "3.8.5"] {
            assert!(chapter_three.body.contains(heading), "Chapter 3 missing {heading}");
        }
        for heading in ["4.1", "4.34"] {
            assert!(chapter_four.body.contains(heading), "Chapter 4 missing {heading}");
        }
        for heading in ["5.1", "5.26"] {
            assert!(chapter_five.body.contains(heading), "Chapter 5 missing {heading}");
        }
    }

    use super::chapters;

    #[test]
    fn formatter_parses_two_column_tables_into_native_rows() {
        let blocks = super::format_study_body(
            "CHAPTER 2 — CELLS\n| Category | Developmental range |\n| --- | --- |\n| Totipotent | Embryonic and extraembryonic lineages |\n",
        );
        let rows: Vec<_> = blocks.iter().filter(|block| block.kind == 7 || block.kind == 8).collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].kind, 7);
        assert_eq!(rows[0].detail, "Developmental range");
        assert_eq!(rows[1].kind, 8);
        assert_eq!(rows[1].detail, "Embryonic and extraembryonic lineages");
    }

    #[test]
    fn supplied_study_chapters_are_embedded_in_book_order() {
        let chapters = chapters();
        let numbers: Vec<u32> = chapters.iter().map(|chapter| chapter.number).collect();
        assert_eq!(numbers, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
    }

    #[test]
    fn chapters_ten_through_thirteen_follow_supplied_textbook_outcomes() {
        let checks: [(u32, &[&str]); 4] = [
            (10, &["10.1 THE IMPORTANCE OF PROTEINS", "10.2 TRANSCRIPTION", "10.3 TRANSLATION", "10.4 PROCESSING A PROTEIN", "MCQ SELF-TEST"]),
            (11, &["11.1 GENE EXPRESSION", "11.2 CONTROL OF GENE EXPRESSION", "11.3 MAXIMISING GENETIC INFORMATION", "11.4 MOST OF THE HUMAN GENOME", "microproteins", "MCQ SELF-TEST"]),
            (12, &["12.1 THE NATURE OF GENE VARIANTS", "12.2 A CLOSER LOOK", "12.3 ALLELIC DISEASES", "12.4 CAUSES OF MUTATION", "12.5 TYPES OF MUTATIONS", "12.6 THE IMPORTANCE OF POSITION", "12.7 DNA REPAIR", "gonadal mosaicism", "MCQ SELF-TEST"]),
            (13, &["13.1 PORTRAIT OF A CHROMOSOME", "13.2 DETECTING CHROMOSOMES", "13.3 ATYPICAL CHROMOSOME NUMBER", "13.4 ATYPICAL CHROMOSOME STRUCTURE", "13.5 UNIPARENTAL DISOMY", "MCQ SELF-TEST"]),
        ];
        let chapters = super::chapters();
        for (number, terms) in checks {
            let chapter = chapters.iter().find(|chapter| chapter.number == number).unwrap();
            let body = chapter.body.to_lowercase();
            for term in terms {
                assert!(body.contains(&term.to_lowercase()), "Chapter {number} missing {term}");
            }
            assert!(chapter.body.contains("ACTIVE RECALL"));
            assert!(chapter.body.contains("SELECTED REFERENCES"));
        }
    }

    #[test]
    fn chapter_nine_covers_replication_fidelity_sequencing_and_repair_cross_reference() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 9)
            .expect("Chapter 9 is embedded");
        let body = chapter.body.to_lowercase();
        for term in [
            "mcm2–7",
            "rnase h",
            "fen1",
            "3′→5′ exonuclease",
            "electropherogram",
            "nanopore sequencing",
            "phred score",
            "short tandem repeats",
            "see chapter 12",
        ] {
            assert!(
                body.contains(&term.to_lowercase()),
                "Chapter 9 is missing required concept: {term}"
            );
        }
    }

    #[test]
    fn chapter_five_exposes_its_numbered_references_in_the_reader() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 5)
            .expect("Chapter 5 is embedded");
        let body = chapter.body.to_lowercase();
        assert!(body.contains("selected references"));
        assert!(body.contains("[r1] national human genome research institute"));
        assert!(body.contains("[r16] genereviews"));
    }

    #[test]
    fn chapter_ten_covers_translation_accuracy_targeting_and_protein_quality_control() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 10)
            .expect("Chapter 10 is embedded");
        let body = chapter.body.to_lowercase();
        for term in [
            "aminoacyl-trna synthetases",
            "a site",
            "p site",
            "e site",
            "ribozyme",
            "kozak",
            "signal recognition particle",
            "ubiquitin",
            "proteasome",
            "cftr p.phe508del",
        ] {
            assert!(
                body.contains(&term.to_lowercase()),
                "Chapter 10 is missing required concept: {term}"
            );
        }
    }

    #[test]
    fn chapter_thirteen_covers_karyotype_notation_methods_chromothripsis_and_upd() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 13)
            .expect("Chapter 13 is embedded");
        let body = chapter.body.to_lowercase();
        for term in [
            "47,xx,+21",
            "45,x",
            "46,xy,t(7;9)",
            "cfDNA screening",
            "screening result, not a diagnosis",
            "chromothripsis",
            "heterodisomy",
            "isodisomy",
            "prader-willi syndrome",
            "angelman syndrome",
            "confined placental mosaicism",
            "cenp-a",
            "trisomy rescue",
            "nucleolar organiser regions",
            "copy-number variant",
        ] {
            assert!(
                body.contains(&term.to_lowercase()),
                "Chapter 13 is missing required concept: {term}"
            );
        }
        let chapter_thirteen_questions: Vec<_> = super::all_quiz_questions()
            .into_iter()
            .filter(|question| question.chapter_number == 13)
            .collect();
        assert_eq!(
            chapter_thirteen_questions.len(),
            16,
            "Chapter 13 must retain all sixteen reviewed MCQs in the 226-question bank"
        );
        assert!(chapter_thirteen_questions.iter().all(|question| {
            question.options.iter().all(|option| !option.trim().is_empty())
                && !question.explanation.trim().is_empty()
        }));
    }

    #[test]
    fn chapter_twelve_covers_repeat_expansions_variant_interpretation_and_repair() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 12)
            .expect("Chapter 12 is embedded");
        for term in [
            "DNA damage is not the same as a mutation",
            "nonsense-mediated decay",
            "Huntington disease",
            "FMR1",
            "variant of uncertain significance",
            "Base excision repair",
            "Nucleotide excision repair",
            "Homologous recombination",
            "Non-homologous end joining",
        ] {
            assert!(
                chapter.body.to_lowercase().contains(&term.to_lowercase()),
                "Chapter 12 is missing required concept: {term}"
            );
        }
    }

    #[test]
    fn quiz_bank_extracts_answered_questions_from_new_chapters() {
        let questions = super::quiz_questions();
        assert_eq!(questions.len(), 63);
        for (chapter, expected) in [(10, 15), (11, 15), (12, 17), (13, 16)] {
            assert_eq!(
                questions.iter().filter(|question| question.chapter_number == chapter).count(),
                expected,
                "Unexpected quiz count for chapter {chapter}"
            );
        }
        assert!(questions.iter().all(|question| {
            !question.question.is_empty()
                && !question.answer.is_empty()
                && question.options.iter().all(|option| !option.is_empty())
                && question.correct_option < 4
        }));
    }

    #[test]
    fn mcq_answer_positions_are_balanced_and_question_stems_are_unique() {
        let questions = super::all_quiz_questions();
        let mut distribution = [0usize; 4];
        let mut stems = std::collections::BTreeSet::new();
        let mut answers_by_chapter: std::collections::BTreeMap<u32, Vec<usize>> =
            std::collections::BTreeMap::new();
        for question in &questions {
            distribution[question.correct_option] += 1;
            answers_by_chapter
                .entry(question.chapter_number)
                .or_default()
                .push(question.correct_option);
            assert!(
                stems.insert(question.stem.to_lowercase()),
                "Duplicate MCQ stem: {}",
                question.stem
            );
        }
        assert_eq!(distribution, [59, 58, 57, 52]);

        // Prevent a visible A-B-C-D answer cycle from making the bank guessable.
        for (chapter, answers) in answers_by_chapter {
            assert!(
                !answers.windows(3).any(|window| {
                    window[0] == window[1] && window[1] == window[2]
                }),
                "Chapter {chapter} contains three consecutive identical answer positions"
            );
            let mut four_question_patterns = std::collections::BTreeSet::new();
            for pattern in answers.windows(4) {
                assert!(
                    four_question_patterns.insert(pattern.to_vec()),
                    "Chapter {chapter} repeats a four-question answer-position pattern"
                );
            }
        }
    }

    #[test]
    fn all_existing_mcqs_are_parsed_with_four_options_and_verified_answers() {
        let questions = super::all_quiz_questions();
        // Keep the parser's chapter inventory aligned with the expanded, reviewed 226-question bank.
        let expected_counts = [25, 18, 20, 20, 20, 15, 15, 15, 15, 15, 15, 17, 16];
        assert_eq!(questions.len(), expected_counts.iter().sum::<usize>());

        for (index, expected) in expected_counts.into_iter().enumerate() {
            let chapter = index as u32 + 1;
            let numbers: Vec<_> = questions.iter()
                .filter(|question| question.chapter_number == chapter)
                .map(|question| question.question_number)
                .collect();
            assert_eq!(numbers, (1..=expected).collect::<Vec<_>>(),
                "Unexpected MCQ numbering for Chapter {chapter}");
        }

        assert!(questions.iter().any(|question| question.chapter_number == 3),
            "Chapter 3 must expose its new MCQ section while retaining short-answer practice");

        for question in &questions {
            assert!(!question.stem.is_empty());
            assert!(question.options.iter().all(|option| !option.trim().is_empty()),
                "Chapter {} question {} has a missing option", question.chapter_number, question.question_number);
            assert!(question.correct_option < 4);
            assert!(!question.explanation.trim().is_empty());
            assert!(question.answer.starts_with(['A', 'B', 'C', 'D'][question.correct_option]));
        }
    }

    #[test]
    fn quiz_parser_handles_separate_option_rows_and_inline_option_rows() {
        let questions = super::all_quiz_questions();
        let chapter_one = questions.iter()
            .find(|question| question.chapter_number == 1 && question.question_number == 1)
            .expect("Chapter 1 question 1 is parsed");
        assert_eq!(chapter_one.stem, "A DNA strand is written 5′-ATGCCAT-3′. Which sequence is its complementary strand when the answer is also written 5′ to 3′?");
        assert_eq!(chapter_one.options[0], "5′-ATGGCAT-3′");
        assert_eq!(chapter_one.correct_option, 0);

        let chapter_two = questions.iter()
            .find(|question| question.chapter_number == 2 && question.question_number == 1)
            .expect("Chapter 2 question 1 is parsed without replacing its short-answer test");
        assert_eq!(chapter_two.stem, "A primary spermatocyte before meiosis I and a mature sperm cell are sampled from the same individual. Which statement correctly compares their ploidy?");
        assert_eq!(chapter_two.options[0], "The primary spermatocyte is diploid (46 chromosomes), whereas the mature sperm is haploid (23).");
        assert_eq!(chapter_two.correct_option, 0);
        assert!(chapter_two.explanation.contains("meiosis"));

        let chapter_three = questions.iter()
            .find(|question| question.chapter_number == 3 && question.question_number == 1)
            .expect("Chapter 3 MCQ bank is parsed alongside its short-answer self-test");
        assert_eq!(chapter_three.stem, "A diploid primary spermatocyte enters meiosis after DNA replication. Which statement correctly distinguishes the two meiotic divisions?");
        assert_eq!(chapter_three.options[1], "Meiosis I separates homologous chromosomes while sister chromatids remain joined; meiosis II separates sister chromatids.");
        assert_eq!(chapter_three.correct_option, 1);
        assert!(chapter_three.explanation.contains("reductional division"));

        let chapter_four = questions.iter()
            .find(|question| question.chapter_number == 4 && question.question_number == 1)
            .expect("Chapter 4 C2/C3 bank is parsed from inline choices");
        assert_eq!(chapter_four.stem, "A heterozygous parent transmits one allele at an autosomal locus to each gamete. Which meiotic event physically explains the separation of the two alleles?");
        assert_eq!(chapter_four.options[1], "Separation of homologous chromosomes during meiosis I.");
        assert_eq!(chapter_four.correct_option, 1);
        assert!(chapter_four.explanation.contains("law of segregation"));

        let chapter_five = questions.iter()
            .find(|question| question.chapter_number == 5 && question.question_number == 1)
            .expect("Chapter 5 C2/C3 bank is parsed from inline choices");
        assert_eq!(chapter_five.stem, "In an Aa × Aa cross, the AA genotype is embryonically lethal, while Aa and aa offspring survive. Among surviving offspring, what proportion is expected to be heterozygous Aa?");
        assert_eq!(chapter_five.options[1], "2/3.");
        assert_eq!(chapter_five.correct_option, 1);
        assert!(chapter_five.explanation.contains("conditional proportion"));

        let chapter_six = questions.iter()
            .find(|question| question.chapter_number == 6 && question.question_number == 1)
            .expect("Chapter 6 question 1 is parsed from the separate answer key");
        assert_eq!(chapter_six.stem, "A patient has a 46,XY karyotype. Which conclusion is scientifically justified?");
        assert_eq!(chapter_six.options[1], "It describes sex-chromosome complement but does not alone establish gonadal anatomy, hormone response, gender identity or sexual orientation.");
        assert_eq!(chapter_six.correct_option, 1);
        assert!(chapter_six.explanation.contains("A karyotype describes chromosome constitution"));

        let chapter_seven = questions.iter()
            .find(|question| question.chapter_number == 7 && question.question_number == 1)
            .expect("Chapter 7 complex-trait bank is parsed from inline choices");
        assert_eq!(chapter_seven.stem, "A trait is influenced by several genes and environmental exposures. Which classification best describes it?");
        assert_eq!(chapter_seven.options[1], "A complex or multifactorial trait.");
        assert_eq!(chapter_seven.correct_option, 1);
        assert!(chapter_seven.explanation.contains("genetic and non-genetic influences"));

        let chapter_eight = questions.iter()
            .find(|question| question.chapter_number == 8 && question.question_number == 1)
            .expect("Chapter 8 behaviour-genetics bank is parsed from inline choices");
        assert_eq!(chapter_eight.stem, "A neuron releases neurotransmitter molecules that cross a synaptic cleft and bind receptors on a postsynaptic cell. Which structure is being described?");
        assert_eq!(chapter_eight.options[2], "A synapse.");
        assert_eq!(chapter_eight.correct_option, 2);
        assert!(chapter_eight.explanation.contains("specialised junction"));

        let chapter_ten = questions.iter()
            .find(|question| question.chapter_number == 10 && question.question_number == 1)
            .expect("Chapter 10 question 1 is parsed from inline choices");
        assert_eq!(chapter_ten.stem, "A missense variant replaces a buried leucine with lysine in a globular enzyme. Which chemical change most directly explains a possible loss of protein stability?");
        assert_eq!(chapter_ten.options[0], "The R group changes from nonpolar and hydrophobic to positively charged.");
        assert_eq!(chapter_ten.correct_option, 0);
        assert!(chapter_ten.explanation.contains("side-chain R group"));

        let chapter_ten_last = questions.iter()
            .find(|question| question.chapter_number == 10 && question.question_number == 15)
            .expect("Chapter 10 question 15 is parsed");
        assert!(chapter_ten_last.stem.contains("26S proteasome"));
        assert_eq!(chapter_ten_last.correct_option, 0);
        assert!(chapter_ten_last.explanation.contains("Polyubiquitin chains"));
    }

    #[test]
    fn chapters_six_through_nine_cover_high_yield_topics_and_revision() {
        let checks: [(u32, &[&str]); 4] = [
            (6, &["SRY", "SOX9", "XIST", "Prader-Willi", "MCQ SELF-TEST", "SELECTED REFERENCES"]),
            (7, &["polygenic", "heritability", "GWAS", "polygenic risk score", "MCQ SELF-TEST"]),
            (8, &["orexin", "C4A", "neurexins", "trio sequencing", "MCQ SELF-TEST"]),
            (9, &["semiconservative", "Okazaki", "PCR", "Sanger sequencing", "next-generation sequencing", "DNA DAMAGE AND GENOME STABILITY", "Mismatch repair", "Lynch syndrome", "xeroderma pigmentosum"]),
        ];

        let chapters = super::chapters();
        for (number, required_terms) in checks {
            let chapter = chapters
                .iter()
                .find(|chapter| chapter.number == number)
                .unwrap_or_else(|| panic!("Chapter {number} is not embedded"));
            for term in required_terms {
                assert!(
                    chapter.body.contains(term),
                    "Chapter {number} is missing required topic: {term}"
                );
            }
            assert!(chapter.body.contains("ACTIVE RECALL"));
            assert!(chapter.body.contains("SELECTED REFERENCES"));
        }
    }

    #[test]
    fn chapter_one_covers_genome_architecture_and_modern_genomics() {
        let chapter = chapters()
            .into_iter()
            .find(|chapter| chapter.number == 1)
            .expect("Chapter 1 is embedded");

        for topic in [
            "1.1 INTRODUCING GENES AND GENOMES",
            "1.2 LEVELS OF GENETICS AND GENOMICS",
            "1.3 APPLICATIONS OF GENETICS AND GENOMICS",
            "1.4 A GLOBAL PERSPECTIVE ON GENOMES",
            "Pangenome",
            "T2T-CHM13",
            "Graph-based pangenome",
            "heteroplasmy",
            "usually transmitted through the maternal line",
            "gene–environment interaction",
            "METAGENOMICS",
            "MCQ SELF-TEST",
            "ANSWER KEY QUICK LIST",
            "PROBLEM 12",
        ] {
            assert!(chapter.body.contains(topic), "Chapter 1 is missing: {topic}");
        }
    }

    #[test]
    fn chapters_three_and_nine_cover_prenatal_genetics_and_repair_pathways() {
        let chapters = super::chapters();
        let chapter_three = chapters.iter().find(|chapter| chapter.number == 3).unwrap();
        for term in ["synaptonemal complex", "Meiosis I nondisjunction", "cfDNA screening", "not a diagnostic fetal test", "Confined placental mosaicism"] {
            assert!(chapter_three.body.contains(term), "Chapter 3 is missing: {term}");
        }
        let chapter_nine = chapters.iter().find(|chapter| chapter.number == 9).unwrap();
        for term in ["9.5 REPLICATION FIDELITY, DNA DAMAGE AND GENOME STABILITY", "Base excision repair", "Nucleotide excision repair", "Homologous recombination", "Lynch syndrome"] {
            assert!(chapter_nine.body.contains(term), "Chapter 9 is missing: {term}");
        }
    }

    #[test]
    fn chapter_two_has_a_precise_cell_biology_glossary() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 2)
            .expect("Chapter 2 is embedded");
        let body = chapter.body.to_lowercase();
        for term in [
            "aneuploidy",
            "autophagy",
            "centromere",
            "chromatin",
            "endosome",
            "kinetochore",
            "microbiota",
            "pluripotent stem cell",
            "progenitor cell",
            "stem-cell niche",
        ] {
            assert!(body.contains(&term.to_lowercase()), "Chapter 2 glossary is missing: {term}");
        }
    }

    #[test]
    fn chapter_three_has_distinct_prenatal_self_test_and_core_glossary() {
        let chapter = super::chapters().into_iter()
            .find(|chapter| chapter.number == 3)
            .expect("Chapter 3 is embedded");
        let body = chapter.body.to_lowercase();
        for term in [
            "confined placental mosaicism",
            "chorionic villus sampling (cvs)",
            "cell-free dna (cfdna) screening",
            "nondisjunction",
            "independent assortment",
        ] {
            assert!(body.contains(&term.to_lowercase()), "Chapter 3 is missing glossary term: {term}");
        }
        assert!(body.contains("how do gestational age and post-fertilization age differ?"));
        assert_eq!(
            body.matches("distinguish cvs from amniocentesis.").count(),
            1,
            "CVS versus amniocentesis should be tested once"
        );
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

    #[test]
    fn one_liners_cover_all_thirteen_chapters_with_exam_ready_depth() {
        let lines = super::one_liners();
        let chapters = super::chapters();
        let mut counts = std::collections::BTreeMap::<u32, usize>::new();
        let mut topics = std::collections::BTreeSet::<(u32, String)>::new();

        for line in &lines {
            *counts.entry(line.chapter_number).or_default() += 1;
            assert!(!line.chapter_title.is_empty());
            assert!(!line.topic.is_empty());
            assert!(!line.text.is_empty());
            let chapter = chapters.iter()
                .find(|chapter| chapter.number == line.chapter_number)
                .expect("Every one-liner belongs to a built-in chapter");
            assert_eq!(line.chapter_title, chapter.title);
            assert!(
                topics.insert((line.chapter_number, line.topic.to_lowercase())),
                "Duplicate topic in chapter {}: {}",
                line.chapter_number,
                line.topic
            );
        }

        assert_eq!(
            counts.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]
        );
        assert_eq!(lines.len(), 780);
        assert!(
            counts.values().all(|count| *count >= 60),
            "Every chapter must contain at least 60 exam-ready one-liners: {counts:?}"
        );
    }

    #[test]
    fn one_liners_are_included_in_the_search_index() {
        let documents = super::search_documents(&chapters());
        let chapter_eight = documents.iter().find(|doc| doc.chapter_number == 8).unwrap();
        assert!(chapter_eight.content.contains("Complement and synaptic pruning"));
    }
    #[test]
    fn chapter_one_numbered_subsections_use_the_same_hierarchy_as_other_chapters() {
        let blocks = super::format_study_body(
            "CHAPTER 1 — THE INFORMATION IN A HUMAN GENOME\n1.1 Introducing Genes and Genomes\n1.1.1 What is genetics?\n",
        );
        let headings: Vec<(i32, String)> = blocks
            .iter()
            .map(|block| (block.kind, block.text.clone()))
            .collect();

        assert_eq!(
            headings,
            vec![
                (3, "1.1 Introducing Genes and Genomes".to_string()),
                (4, "1.1.1 What is genetics?".to_string()),
            ]
        );
    }

}
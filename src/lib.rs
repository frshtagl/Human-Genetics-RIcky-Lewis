pub mod book;
pub mod content;
pub mod storage;

use book::{BookManifest, BookPage};
use content::{StudyChapter, all_quiz_questions, chapters, format_study_body, one_liners, search_documents};
use slint::{ComponentHandle, Image, ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use storage::{LocalStore, SearchHit, StudySearchHit};

slint::include_modules!();

#[derive(Clone)]
enum SearchTarget {
    Study(usize),
    Page { page_id: String },
}

struct AppState {
    chapters: Vec<StudyChapter>,
    manifest: Option<BookManifest>,
    book_dir: PathBuf,
    store: LocalStore,
    selected_chapter: usize,
    current_source_id: Option<String>,
    current_page_id: Option<String>,
    current_page_index: usize,
    resume_page_id: Option<String>,
    search_targets: Vec<SearchTarget>,
    bookmark_targets: Vec<SearchTarget>,
    view_history: Vec<String>,
    storage_warning: Option<String>,
    book_package_warning: Option<String>,
    quiz_questions: Vec<content::QuizQuestion>,
    quiz_visible_indices: Vec<usize>,
    quiz_current_position: usize,
}

fn open_store(
    database_path: &Path,
) -> Result<(LocalStore, Option<String>), Box<dyn std::error::Error>> {
    match LocalStore::open(database_path) {
        Ok(store) => Ok((store, None)),
        Err(error) => {
            eprintln!(
                "Persistent local database could not be opened at {}: {error}",
                database_path.display()
            );
            Ok((
                LocalStore::in_memory()?,
                Some(
                    "Temporary storage active; bookmarks and settings will not persist"
                        .to_string(),
                ),
            ))
        }
    }
}

fn set_app_status(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    message: &str,
) {
    let warnings = {
        let state_ref = state.borrow();
        [
            state_ref.storage_warning.clone(),
            state_ref.book_package_warning.clone(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
    };

    let status = if warnings.is_empty() {
        message.to_string()
    } else if message.starts_with("Offline ·") {
        warnings.join(" · ")
    } else {
        format!("{message} · {}", warnings.join(" · "))
    };
    ui.set_app_status(status.into());
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(items)))
}

fn one_liner_counts() -> BTreeMap<u32, usize> {
    let mut counts = BTreeMap::new();
    for line in one_liners() {
        *counts.entry(line.chapter_number).or_insert(0) += 1;
    }
    counts
}

fn chapter_rows(chapters: &[StudyChapter]) -> ModelRc<ChapterRow> {
    let counts = one_liner_counts();
    model(
        chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| ChapterRow {
                number: format!("{:02}", chapter.number).into(),
                chapter_number: chapter.number as i32,
                title: chapter.title.into(),
                subtitle: chapter.subtitle.into(),
                one_liner_label: format!(
                    "ONE-LINERS · {}",
                    counts.get(&chapter.number).copied().unwrap_or(0)
                )
                .into(),
                index: index as i32,
            })
            .collect(),
    )
}

fn one_liner_filter_matches(chapter_number: u32, chapter_filter: i32) -> bool {
    chapter_filter == 0 || chapter_number as i32 == chapter_filter
}

fn one_liner_groups(chapter_filter: i32) -> ModelRc<OneLinerGroup> {
    let mut grouped = BTreeMap::<u32, (String, Vec<content::OneLiner>)>::new();

    for line in one_liners() {
        if !one_liner_filter_matches(line.chapter_number, chapter_filter) {
            continue;
        }
        grouped
            .entry(line.chapter_number)
            .or_insert_with(|| (line.chapter_title.clone(), Vec::new()))
            .1
            .push(line);
    }

    model(
        grouped
            .into_iter()
            .map(|(chapter_number, (chapter_title, lines))| {
                let count_label = format!("{} HIGH-YIELD POINTS", lines.len());
                let rows = lines
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| OneLinerRow {
                        number: format!("{:02}", index + 1).into(),
                        topic: line.topic.into(),
                        text: line.text.into(),
                    })
                    .collect();

                OneLinerGroup {
                    chapter_number: chapter_number as i32,
                    chapter_label: format!("CH {:02}", chapter_number).into(),
                    chapter_title: chapter_title.into(),
                    count_label: count_label.into(),
                    lines: model(rows),
                }
            })
            .collect(),
    )
}

fn one_liner_summary(chapter_filter: i32) -> String {
    if chapter_filter == 0 {
        return format!(
            "{} exam-focused revision points across all thirteen chapters. Choose a chapter for focused recall.",
            one_liners().len()
        );
    }

    let chapter_number = chapter_filter as u32;
    let count = one_liner_counts().get(&chapter_number).copied().unwrap_or(0);
    match chapters().into_iter().find(|chapter| chapter.number == chapter_number) {
        Some(chapter) if count > 0 => format!(
            "{} exam-focused revision points for Chapter {} · {}.",
            count, chapter.number, chapter.title
        ),
        _ => "No one-liners are available for this chapter.".to_string(),
    }
}

fn quiz_question_rows(questions: &[content::QuizQuestion]) -> ModelRc<QuizRow> {
    model(
        questions
            .iter()
            .enumerate()
            .map(|(index, question)| QuizRow {
                index: index as i32,
                chapter: format!("CHAPTER {}", question.chapter_number).into(),
                chapter_number: question.chapter_number as i32,
                question_label: format!("QUESTION {}", question.question_number).into(),
                question: question.question.clone().into(),
                stem: question.stem.clone().into(),
                option_a: question.options[0].clone().into(),
                option_b: question.options[1].clone().into(),
                option_c: question.options[2].clone().into(),
                option_d: question.options[3].clone().into(),
                correct_option: question.correct_option as i32,
                explanation: question.explanation.clone().into(),
                answer: question.answer.clone().into(),
            })
            .collect(),
    )
}

fn quiz_indices_for_filter(
    questions: &[content::QuizQuestion],
    chapter_filter: i32,
) -> Vec<usize> {
    questions
        .iter()
        .enumerate()
        .filter_map(|(index, question)| {
            (chapter_filter == 0 || question.chapter_number as i32 == chapter_filter)
                .then_some(index)
        })
        .collect()
}

fn bounded_quiz_position(current: usize, count: usize, direction: i32) -> usize {
    if count == 0 {
        return 0;
    }
    let current = current.min(count - 1);
    if direction < 0 {
        current.saturating_sub(1)
    } else {
        current.saturating_add(1).min(count - 1)
    }
}

fn set_quiz_filter(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    chapter_filter: i32,
) {
    let (first_index, count) = {
        let mut state_ref = state.borrow_mut();
        state_ref.quiz_visible_indices =
            quiz_indices_for_filter(&state_ref.quiz_questions, chapter_filter);
        state_ref.quiz_current_position = 0;
        (
            state_ref.quiz_visible_indices.first().copied(),
            state_ref.quiz_visible_indices.len(),
        )
    };

    ui.set_quiz_current_question_index(first_index.map(|index| index as i32).unwrap_or(-1));
    ui.set_quiz_current_position(0);
    ui.set_quiz_question_count(count as i32);
    let progress = if count == 0 {
        "No MCQs in this chapter".to_string()
    } else {
        format!("QUESTION 1 OF {count}")
    };
    ui.set_quiz_progress_label(progress.into());
}

fn step_quiz_question(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    direction: i32,
) {
    let (global_index, position, count) = {
        let mut state_ref = state.borrow_mut();
        let count = state_ref.quiz_visible_indices.len();
        if count == 0 {
            return;
        }
        let position =
            bounded_quiz_position(state_ref.quiz_current_position, count, direction);
        state_ref.quiz_current_position = position;
        (state_ref.quiz_visible_indices[position], position, count)
    };

    ui.set_quiz_current_question_index(global_index as i32);
    ui.set_quiz_current_position(position as i32);
    ui.set_quiz_progress_label(format!("QUESTION {} OF {count}", position + 1).into());
}

fn source_label(manifest: &BookManifest, source_id: &str) -> String {
    manifest
        .source(source_id)
        .map(|source| {
            if source.kind == "front_matter" {
                "Front Matter".to_string()
            } else if let Some(number) = source.chapter_number {
                format!("Chapter {number} · {}", source.title)
            } else {
                source.title.clone()
            }
        })
        .unwrap_or_else(|| source_id.to_string())
}

fn page_label(manifest: &BookManifest, page: &BookPage) -> String {
    let printed = page
        .printed_page
        .as_deref()
        .filter(|value| !value.is_empty() && *value != "null")
        .map(|value| format!("Printed page {value}"))
        .unwrap_or_else(|| format!("PDF page {}", page.source_page));

    format!("{} · {printed}", source_label(manifest, &page.source_id))
}

fn navigate_to(ui: &AppWindow, state: &Rc<RefCell<AppState>>, view: &str) {
    let current = ui.get_active_view().to_string();
    if current == view {
        return;
    }

    let mut state_ref = state.borrow_mut();
    if view == "home" {
        state_ref.view_history.clear();
    } else {
        state_ref.view_history.push(current);
        if state_ref.view_history.len() > 32 {
            state_ref.view_history.remove(0);
        }
    }
    drop(state_ref);
    ui.set_active_view(view.into());
}

fn navigate_back(ui: &AppWindow, state: &Rc<RefCell<AppState>>) {
    let previous = state
        .borrow_mut()
        .view_history
        .pop()
        .unwrap_or_else(|| "home".to_string());
    ui.set_active_view(previous.into());
}

fn chapter_section_rows(chapter_number: u32, blocks: &[content::ContentBlock]) -> Vec<StudySectionRow> {
    let mut numbered_headings: Vec<(usize, String, i32)> = Vec::new();
    let mut section_indices = BTreeMap::<String, i32>::new();

    for (block_index, block) in blocks.iter().enumerate() {
        if block.kind != 3 && block.kind != 4 {
            continue;
        }

        let heading_number = block.text.split_whitespace().next().unwrap_or_default();
        let parts: Vec<&str> = heading_number.split('.').collect();
        if parts.len() < 2
            || parts[0].parse::<u32>().ok() != Some(chapter_number)
            || parts.iter().any(|part| {
                part.is_empty() || !part.chars().all(|character| character.is_ascii_digit())
            })
        {
            continue;
        }

        let block_index = block_index as i32;
        section_indices.insert(heading_number.to_string(), block_index);
        numbered_headings.push((block_index as usize, heading_number.to_string(), (parts.len() - 1) as i32));
    }

    let mut rows: Vec<StudySectionRow> = numbered_headings
        .into_iter()
        .filter_map(|(block_index, heading_number, level)| {
            let parent_index = if level == 1 {
                -1
            } else {
                let parts: Vec<&str> = heading_number.split('.').collect();
                let parent_number = parts[..parts.len() - 1].join(".");
                *section_indices.get(&parent_number)?
            };

            Some(StudySectionRow {
                block_index: block_index as i32,
                parent_index,
                level,
                label: blocks[block_index].text.clone().into(),
                child_count: 0,
            })
        })
        .collect();

    let mut child_counts = BTreeMap::<i32, i32>::new();
    for row in &rows {
        if row.parent_index >= 0 {
            *child_counts.entry(row.parent_index).or_default() += 1;
        }
    }
    for row in &mut rows {
        row.child_count = child_counts.get(&row.block_index).copied().unwrap_or(0);
    }

    rows
}


fn drawer_section_rows(chapters: &[StudyChapter]) -> Vec<DrawerSectionRow> {
    let mut rows = Vec::new();
    for (chapter_index, chapter) in chapters.iter().enumerate() {
        let blocks = format_study_body(chapter.body);
        rows.extend(chapter_section_rows(chapter.number, &blocks).into_iter().map(|section| {
            DrawerSectionRow {
                chapter_index: chapter_index as i32,
                block_index: section.block_index,
                parent_index: section.parent_index,
                level: section.level,
                label: section.label,
                child_count: section.child_count,
            }
        }));
    }
    rows
}

fn select_chapter(ui: &AppWindow, state: &Rc<RefCell<AppState>>, index: usize) {
    let chapter = {
        let state = state.borrow();
        state.chapters.get(index).cloned()
    };

    if let Some(chapter) = chapter {
        state.borrow_mut().selected_chapter = index;
        ui.set_study_title(chapter.title.into());
        ui.set_study_subtitle(chapter.subtitle.into());
        ui.set_study_chapter_number(chapter.number as i32);
        ui.set_drawer_expanded_chapter(index as i32);
        ui.set_drawer_expanded_section(-1);
        let blocks = format_study_body(chapter.body);
        let study_blocks = blocks
            .into_iter()
            .map(|block| StudyBlock {
                kind: block.kind,
                text: block.text.into(),
                detail: block.detail.into(),
            })
            .collect();
        ui.set_jump_target(-1);
        ui.set_study_blocks(model(study_blocks));
        navigate_to(ui, state, "study");
    }
}



fn drawer_expanded_section_for_target(rows: &[StudySectionRow], block_index: i32) -> i32 {
    let Some(row) = rows.iter().find(|row| row.block_index == block_index) else {
        return -1;
    };

    if row.level > 1 {
        row.parent_index
    } else if row.child_count > 0 {
        row.block_index
    } else {
        -1
    }
}

fn select_chapter_section(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    chapter_index: usize,
    block_index: i32,
) {
    let expanded_section = {
        let state_ref = state.borrow();
        state_ref.chapters.get(chapter_index).map(|chapter| {
            let blocks = format_study_body(chapter.body);
            let rows = chapter_section_rows(chapter.number, &blocks);
            drawer_expanded_section_for_target(&rows, block_index)
        }).unwrap_or(-1)
    };

    select_chapter(ui, state, chapter_index);
    ui.set_drawer_expanded_section(expanded_section);
    ui.set_jump_target(block_index);
    ui.set_jump_request(ui.get_jump_request() + 1);
}

fn open_page(ui: &AppWindow, state: &Rc<RefCell<AppState>>, page_id: &str) {
    if state.borrow().manifest.is_none() {
        ui.set_page_label("No original page package is loaded".into());
        ui.set_page_text("The built-in high-yield study guide is available offline. To read original textbook pages, import your private .local-book package.".into());
        ui.set_has_page_image(false);
        navigate_to(ui, state, "reader");
        return;
    }

    let page_context = {
        let state_ref = state.borrow();
        let manifest = state_ref
            .manifest
            .as_ref()
            .expect("manifest presence checked before opening a page");
        let Some(page) = manifest.page(page_id).cloned() else {
            return;
        };

        let index = manifest
            .pages_for_source(&page.source_id)
            .position(|candidate| candidate.id == page.id)
            .unwrap_or(0);

        (
            page.clone(),
            index,
            page_label(manifest, &page),
            manifest.image_path(&state_ref.book_dir, &page),
        )
    };

    let (page, index, label, image_path) = page_context;
    let image = image_path.and_then(|path| Image::load_from_path(&path).ok());

    ui.set_page_label(label.into());
    ui.set_page_text(page.text.clone().into());
    ui.set_has_page_image(image.is_some());
    ui.set_page_image(image.unwrap_or_default());
    navigate_to(ui, state, "reader");

    let save_result = {
        let mut state_ref = state.borrow_mut();
        state_ref.current_source_id = Some(page.source_id.clone());
        state_ref.current_page_id = Some(page.id.clone());
        state_ref.current_page_index = index;
        state_ref.resume_page_id = Some(page.id.clone());
        state_ref
            .store
            .save_reading_position(&page.source_id, &page.id)
    };
    if let Err(error) = save_result {
        eprintln!("Could not save the original-page reading position: {error}");
        set_app_status(ui, state, "Could not save the reading position");
    }
}

fn step_page(ui: &AppWindow, state: &Rc<RefCell<AppState>>, direction: i32) {
    let target = {
        let state_ref = state.borrow();
        let (Some(manifest), Some(source_id)) = (
            state_ref.manifest.as_ref(),
            state_ref.current_source_id.as_deref(),
        ) else {
            return;
        };

        let pages: Vec<&BookPage> = manifest.pages_for_source(source_id).collect();
        let next_index = if direction < 0 {
            state_ref.current_page_index.checked_sub(1)
        } else {
            let candidate = state_ref.current_page_index + 1;
            (candidate < pages.len()).then_some(candidate)
        };

        next_index.and_then(|index| pages.get(index).map(|page| page.id.clone()))
    };

    if let Some(page_id) = target {
        open_page(ui, state, &page_id);
    }
}

fn search_library(ui: &AppWindow, state: &Rc<RefCell<AppState>>, query: &str) {
    if query.trim().is_empty() {
        state.borrow_mut().search_targets.clear();
        ui.set_search_results(model(Vec::<SearchRow>::new()));
        return;
    }

    let (study_result, page_result, chapters, manifest) = {
        let state_ref = state.borrow();
        (
            state_ref.store.search_study(query, 12),
            state_ref.store.search(query, 12),
            state_ref.chapters.clone(),
            state_ref.manifest.clone(),
        )
    };
    let (study_hits, page_hits) = match (study_result, page_result) {
        (Ok(study_hits), Ok(page_hits)) => (study_hits, page_hits),
        (Err(error), _) | (_, Err(error)) => {
            eprintln!("Local library search failed: {error}");
            state.borrow_mut().search_targets.clear();
            ui.set_search_results(model(Vec::<SearchRow>::new()));
            set_app_status(ui, state, "Search could not access the local index");
            return;
        }
    };

    let mut targets = Vec::new();
    let mut rows = Vec::new();

    for hit in study_hits {
        if let Some(index) = chapters.iter().position(|chapter| chapter.id == hit.id) {
            rows.push(study_search_row(&hit, rows.len()));
            targets.push(SearchTarget::Study(index));
        }
    }

    if let Some(manifest) = manifest.as_ref() {
        for hit in page_hits {
            rows.push(page_search_row(&hit, manifest, rows.len()));
            targets.push(SearchTarget::Page {
                page_id: hit.page_id,
            });
        }
    }

    state.borrow_mut().search_targets = targets;
    ui.set_search_results(model(rows));
}

fn study_search_row(hit: &StudySearchHit, index: usize) -> SearchRow {
    SearchRow {
        title: format!("Chapter {} · {}", hit.chapter_number, hit.chapter_title).into(),
        detail: format!("High-yield notes · {}", hit.section_title).into(),
        excerpt: hit.excerpt.clone().into(),
        index: index as i32,
    }
}

fn page_search_row(hit: &SearchHit, manifest: &BookManifest, index: usize) -> SearchRow {
    let source = source_label(manifest, &hit.source_id);
    let page = hit
        .printed_page
        .as_deref()
        .filter(|value| !value.is_empty() && *value != "null")
        .map(|value| format!("Printed page {value}"))
        .unwrap_or_else(|| format!("PDF page {}", hit.source_page));

    SearchRow {
        title: hit
            .section_title
            .clone()
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| source.clone())
            .into(),
        detail: format!("{source} · {page}").into(),
        excerpt: hit.excerpt.clone().into(),
        index: index as i32,
    }
}

fn open_target(ui: &AppWindow, state: &Rc<RefCell<AppState>>, target: SearchTarget) {
    match target {
        SearchTarget::Study(index) => select_chapter(ui, state, index),
        SearchTarget::Page { page_id } => open_page(ui, state, &page_id),
    }
}

fn refresh_bookmarks(ui: &AppWindow, state: &Rc<RefCell<AppState>>) {
    let (bookmark_result, chapters, manifest) = {
        let state_ref = state.borrow();
        (
            state_ref.store.bookmarks(),
            state_ref.chapters.clone(),
            state_ref.manifest.clone(),
        )
    };
    let bookmarks = match bookmark_result {
        Ok(bookmarks) => bookmarks,
        Err(error) => {
            eprintln!("Could not read saved bookmarks: {error}");
            state.borrow_mut().bookmark_targets.clear();
            ui.set_bookmark_items(model(Vec::<BookmarkRow>::new()));
            set_app_status(ui, state, "Saved items could not be loaded");
            return;
        }
    };

    let mut rows = Vec::new();
    let mut targets = Vec::new();

    for bookmark in bookmarks {
        if let Some(index) = chapters
            .iter()
            .position(|chapter| chapter.id == bookmark.page_id)
        {
            let chapter = &chapters[index];
            rows.push(BookmarkRow {
                title: format!("Chapter {} · {}", chapter.number, chapter.title).into(),
                detail: "Saved high-yield study notes".into(),
                index: targets.len() as i32,
            });
            targets.push(SearchTarget::Study(index));
            continue;
        }

        if let Some(manifest) = manifest.as_ref() {
            if let Some(page) = manifest.page(&bookmark.page_id) {
                rows.push(BookmarkRow {
                    title: page_label(manifest, page).into(),
                    detail: "Saved original textbook page".into(),
                    index: targets.len() as i32,
                });
                targets.push(SearchTarget::Page {
                    page_id: bookmark.page_id,
                });
            }
        }
    }

    state.borrow_mut().bookmark_targets = targets;
    ui.set_bookmark_items(model(rows));
}

fn bookmark_current(ui: &AppWindow, state: &Rc<RefCell<AppState>>) {
    let (active_view, chapter_id, page_id) = {
        let state_ref = state.borrow();
        (
            ui.get_active_view().to_string(),
            state_ref
                .chapters
                .get(state_ref.selected_chapter)
                .map(|chapter| chapter.id.to_string()),
            state_ref.current_page_id.clone(),
        )
    };

    let (target_id, note) = if active_view == "reader" {
        (page_id, Some("Original textbook page"))
    } else {
        (chapter_id, Some("High-yield study chapter"))
    };

    if let Some(target_id) = target_id {
        let result = state.borrow().store.add_bookmark(&target_id, note);

        if result.is_ok() {
            set_app_status(ui, state, "Bookmark saved");
            refresh_bookmarks(ui, state);
        } else {
            eprintln!("Could not save bookmark: {}", result.unwrap_err());
            set_app_status(ui, state, "Could not save bookmark");
        }
    } else {
        set_app_status(ui, state, "No current chapter or original page to save");
    }
}

fn open_search_result(ui: &AppWindow, state: &Rc<RefCell<AppState>>, index: usize) {
    let target = state.borrow().search_targets.get(index).cloned();
    if let Some(target) = target {
        open_target(ui, state, target);
    }
}

fn open_bookmark(ui: &AppWindow, state: &Rc<RefCell<AppState>>, index: usize) {
    let target = state.borrow().bookmark_targets.get(index).cloned();
    if let Some(target) = target {
        open_target(ui, state, target);
    }
}

fn resume_reading(ui: &AppWindow, state: &Rc<RefCell<AppState>>) {
    let page_id = state.borrow().resume_page_id.clone();
    if let Some(page_id) = page_id {
        open_page(ui, state, &page_id);
    } else {
        set_app_status(ui, state, "No original-page reading position saved yet");
    }
}

fn run_app(data_dir: PathBuf, book_dir: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(&data_dir)?;

    let database_path = data_dir.join("reader.sqlite3");
    let (mut store, storage_warning) = open_store(&database_path)?;
    let study_chapters = chapters();
    let study_documents = search_documents(&study_chapters);
    store.rebuild_study_index(&study_documents)?;

    let manifest_path = book_dir.join("manifest.json");
    let (manifest, book_package_warning) = match BookManifest::load(&manifest_path) {
        Ok(manifest) => (Some(manifest), None),
        Err(error) if manifest_path.exists() => {
            eprintln!("Could not load local book package {}: {error}", manifest_path.display());
            (
                None,
                Some(
                    "Local book package is invalid; original pages are unavailable".to_string(),
                ),
            )
        }
        Err(_) => (None, None),
    };
    if let Some(manifest) = manifest.as_ref() {
        store.rebuild_search_index(manifest)?;
    }

    let mut storage_warning = storage_warning;
    let resume_page_id = match store.last_reading_position() {
        Ok(position) => position
            .map(|(_source_id, page_id)| page_id)
            .filter(|page_id| {
                manifest
                    .as_ref()
                    .is_some_and(|book| book.page(page_id).is_some())
            }),
        Err(error) => {
            eprintln!("Could not restore the original-page reading position: {error}");
            storage_warning.get_or_insert_with(|| {
                "Local reading history could not be read".to_string()
            });
            None
        }
    };

    let quiz_questions = all_quiz_questions();
    let quiz_question_model = quiz_question_rows(&quiz_questions);
    let quiz_visible_indices = (0..quiz_questions.len()).collect::<Vec<_>>();

    let status = if let Some(manifest) = manifest.as_ref() {
        format!(
            "Offline · {} study chapters · {} original pages",
            study_chapters.len(),
            manifest.pages.len()
        )
    } else {
        format!(
            "Offline · {} study chapters · text-first mode",
            study_chapters.len()
        )
    };

    let state = Rc::new(RefCell::new(AppState {
        chapters: study_chapters,
        manifest,
        book_dir,
        store,
        selected_chapter: 0,
        current_source_id: None,
        current_page_id: None,
        current_page_index: 0,
        resume_page_id,
        search_targets: Vec::new(),
        bookmark_targets: Vec::new(),
        view_history: Vec::new(),
        storage_warning,
        book_package_warning,
        quiz_questions,
        quiz_visible_indices,
        quiz_current_position: 0,
    }));

    let ui = AppWindow::new()?;
    let (saved_dark_mode, saved_font_size, saved_color_scheme) = {
        let state_ref = state.borrow();
        let dark_mode = state_ref.store.preference("dark_mode").ok().flatten()
            .as_deref() == Some("true");
        let font_size = state_ref.store.preference("reading_font_size").ok().flatten()
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|value| (12..=24).contains(value))
            .unwrap_or(16);
        let color_scheme = state_ref.store.preference("color_scheme").ok().flatten()
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|value| (0..=2).contains(value))
            .unwrap_or(0);
        (dark_mode, font_size, color_scheme)
    };
    ui.set_dark_mode(saved_dark_mode);
    ui.set_reading_font_size(saved_font_size);
    ui.set_color_scheme(saved_color_scheme);
    let chapter_list = state.borrow().chapters.clone();
    ui.set_chapters(chapter_rows(&chapter_list));
    ui.set_drawer_sections(model(drawer_section_rows(&chapter_list)));
    ui.set_one_liner_groups(one_liner_groups(0));
    ui.set_one_liner_summary(one_liner_summary(0).into());
    let initial_quiz_count = state.borrow().quiz_visible_indices.len();
    ui.set_quiz_questions(quiz_question_model);
    ui.set_quiz_current_question_index(0);
    ui.set_quiz_current_position(0);
    ui.set_quiz_question_count(initial_quiz_count as i32);
    ui.set_quiz_progress_label(format!("QUESTION 1 OF {initial_quiz_count}").into());
    ui.set_quiz_score_label("0 correct · 0 answered".into());

    let quiz_score = Rc::new(RefCell::new((0usize, 0usize)));
    let weak = ui.as_weak();
    let score_for_answer = quiz_score.clone();
    ui.on_quiz_question_answered(move |correct| {
        let (correct_count, answered_count) = {
            let mut score = score_for_answer.borrow_mut();
            score.1 += 1;
            if correct {
                score.0 += 1;
            }
            *score
        };
        if let Some(ui) = weak.upgrade() {
            ui.set_quiz_score_label(
                format!("{correct_count} correct · {answered_count} answered").into(),
            );
        }
    });

    let weak = ui.as_weak();
    let score_for_reset = quiz_score.clone();
    ui.on_quiz_reset_requested(move || {
        *score_for_reset.borrow_mut() = (0, 0);
        if let Some(ui) = weak.upgrade() {
            ui.set_quiz_score_label("0 correct · 0 answered".into());
        }
    });

    let weak = ui.as_weak();
    ui.on_one_liner_filter_changed(move |chapter_filter| {
        if let Some(ui) = weak.upgrade() {
            ui.set_one_liner_groups(one_liner_groups(chapter_filter));
            ui.set_one_liner_summary(one_liner_summary(chapter_filter).into());
        }
    });

    let weak = ui.as_weak();
    let state_for_quiz_filter = state.clone();
    ui.on_quiz_filter_changed(move |chapter_filter| {
        if let Some(ui) = weak.upgrade() {
            set_quiz_filter(&ui, &state_for_quiz_filter, chapter_filter);
        }
    });

    let weak = ui.as_weak();
    let state_for_quiz_step = state.clone();
    ui.on_quiz_step_requested(move |direction| {
        if let Some(ui) = weak.upgrade() {
            step_quiz_question(&ui, &state_for_quiz_step, direction);
        }
    });

    set_app_status(&ui, &state, &status);
    ui.set_search_results(model(Vec::<SearchRow>::new()));
    ui.set_search_query("".into());
    ui.set_bookmark_items(model(Vec::<BookmarkRow>::new()));

    select_chapter(&ui, &state, 0);
    ui.set_active_view("home".into());
    state.borrow_mut().view_history.clear();
    refresh_bookmarks(&ui, &state);

    let weak = ui.as_weak();
    let state_for_nav = state.clone();
    ui.on_navigate(move |view| {
        if let Some(ui) = weak.upgrade() {
            navigate_to(&ui, &state_for_nav, view.as_str());
            if view.as_str() == "reader" && state_for_nav.borrow().manifest.is_none() {
                ui.set_page_label("Original page package not installed".into());
                ui.set_page_text("Your high-yield study notes are built into this app and work offline. To browse the original textbook pages, run the PDF importer on your own files and place the generated .local-book package in the app's private book-package directory.".into());
                ui.set_has_page_image(false);
            }
        }
    });

    let weak = ui.as_weak();
    let state_for_back = state.clone();
    ui.on_navigate_back(move || {
        if let Some(ui) = weak.upgrade() {
            navigate_back(&ui, &state_for_back);
        }
    });

    let weak = ui.as_weak();
    let state_for_theme = state.clone();
    ui.on_dark_mode_changed(move |enabled| {
        let result = state_for_theme.borrow().store.set_preference(
            "dark_mode",
            if enabled { "true" } else { "false" },
        );
        if let Err(error) = result {
            eprintln!("Could not save dark-mode preference: {error}");
            if let Some(ui) = weak.upgrade() {
                set_app_status(&ui, &state_for_theme, "Could not save appearance preference");
            }
        }
    });

    let weak = ui.as_weak();
    let state_for_palette = state.clone();
    ui.on_color_scheme_changed(move |scheme| {
        let safe_scheme = scheme.clamp(0, 2);
        let result = state_for_palette.borrow().store.set_preference(
            "color_scheme",
            &safe_scheme.to_string(),
        );
        if let Err(error) = result {
            eprintln!("Could not save palette preference: {error}");
            if let Some(ui) = weak.upgrade() {
                set_app_status(&ui, &state_for_palette, "Could not save appearance preference");
            }
        }
    });

    let weak = ui.as_weak();
    let state_for_font = state.clone();
    ui.on_font_size_changed(move |size| {
        let result = state_for_font.borrow().store.set_preference(
            "reading_font_size",
            &size.to_string(),
        );
        if let Err(error) = result {
            eprintln!("Could not save reading-size preference: {error}");
            if let Some(ui) = weak.upgrade() {
                set_app_status(&ui, &state_for_font, "Could not save reading preference");
            }
        }
    });

    let weak = ui.as_weak();
    let state_for_chapter = state.clone();
    ui.on_select_chapter(move |index| {
        if let Some(ui) = weak.upgrade() {
            select_chapter(&ui, &state_for_chapter, index.max(0) as usize);
        }
    });

    let weak = ui.as_weak();
    let state_for_section = state.clone();
    ui.on_select_chapter_section(move |chapter_index, block_index| {
        if let Some(ui) = weak.upgrade() {
            select_chapter_section(
                &ui,
                &state_for_section,
                chapter_index.max(0) as usize,
                block_index,
            );
        }
    });

    let weak = ui.as_weak();
    let state_for_search = state.clone();
    ui.on_search_request(move |query| {
        if let Some(ui) = weak.upgrade() {
            ui.set_search_query(query.clone());
            search_library(&ui, &state_for_search, query.as_str());
        }
    });

    let weak = ui.as_weak();
    let state_for_result = state.clone();
    ui.on_open_search_result(move |index| {
        if let Some(ui) = weak.upgrade() {
            open_search_result(&ui, &state_for_result, index.max(0) as usize);
        }
    });

    let weak = ui.as_weak();
    let state_for_bookmark = state.clone();
    ui.on_bookmark_current(move || {
        if let Some(ui) = weak.upgrade() {
            bookmark_current(&ui, &state_for_bookmark);
        }
    });

    let weak = ui.as_weak();
    let state_for_open_bookmark = state.clone();
    ui.on_open_bookmark(move |index| {
        if let Some(ui) = weak.upgrade() {
            open_bookmark(&ui, &state_for_open_bookmark, index.max(0) as usize);
        }
    });

    let weak = ui.as_weak();
    let state_for_remove_bookmark = state.clone();
    ui.on_remove_bookmark(move |index| {
        if let Some(ui) = weak.upgrade() {
            let target = state_for_remove_bookmark
                .borrow()
                .bookmark_targets
                .get(index.max(0) as usize)
                .cloned();
            let bookmark_id = match target {
                Some(SearchTarget::Study(chapter_index)) => state_for_remove_bookmark
                    .borrow()
                    .chapters
                    .get(chapter_index)
                    .map(|chapter| chapter.id.to_string()),
                Some(SearchTarget::Page { page_id }) => Some(page_id),
                None => None,
            };
            if let Some(bookmark_id) = bookmark_id {
                let result = state_for_remove_bookmark
                    .borrow()
                    .store
                    .remove_bookmark(&bookmark_id);
                match result {
                    Ok(()) => {
                        set_app_status(&ui, &state_for_remove_bookmark, "Bookmark removed");
                        refresh_bookmarks(&ui, &state_for_remove_bookmark);
                    }
                    Err(error) => {
                        eprintln!("Could not remove bookmark: {error}");
                        set_app_status(&ui, &state_for_remove_bookmark, "Could not remove bookmark");
                    }
                }
            }
        }
    });

    let weak = ui.as_weak();
    let state_for_previous = state.clone();
    ui.on_previous_page(move || {
        if let Some(ui) = weak.upgrade() {
            step_page(&ui, &state_for_previous, -1);
        }
    });

    let weak = ui.as_weak();
    let state_for_next = state.clone();
    ui.on_next_page(move || {
        if let Some(ui) = weak.upgrade() {
            step_page(&ui, &state_for_next, 1);
        }
    });

    let weak = ui.as_weak();
    let state_for_resume = state.clone();
    ui.on_resume_reading(move || {
        if let Some(ui) = weak.upgrade() {
            resume_reading(&ui, &state_for_resume);
        }
    });

    ui.run()?;
    Ok(())
}

pub fn run_desktop() -> Result<(), Box<dyn std::error::Error>> {
    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let book_dir = std::env::var_os("HGR_BOOK_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| current_dir.join(".local-book"));
    let data_dir = current_dir.join(".hgr-data");
    run_app(data_dir, book_dir)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = slint::android::init(app.clone()) {
        eprintln!("Could not initialize Android backend: {error}");
        return;
    }

    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| Path::new(".").to_path_buf());
    let book_dir = data_dir.join("book-package");
    let app_data_dir = data_dir.join("human-genetics-reader");

    if let Err(error) = run_app(app_data_dir, book_dir) {
        eprintln!("Human Genetics failed: {error}");
    }
}


#[cfg(test)]
mod chapter_navigation_tests {
    use super::*;



    fn temporary_test_directory(label: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "human-genetics-{label}-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temporary test directory");
        path
    }

    #[test]
    fn chapter_navigation_has_a_correct_one_liner_entry_for_every_chapter() {
        let counts = one_liner_counts();
        for chapter in chapters() {
            let count = counts.get(&chapter.number).copied().unwrap_or(0);
            assert_eq!(
                count, 60,
                "Chapter {} should expose its 60 one-liners in navigation",
                chapter.number
            );
            assert_eq!(format!("ONE-LINERS · {count}"), "ONE-LINERS · 60");
        }
    }

    #[test]
    fn one_liner_filter_returns_all_or_only_the_selected_chapter() {
        let lines = one_liners();
        assert_eq!(
            lines.iter().filter(|line| one_liner_filter_matches(line.chapter_number, 0)).count(),
            780
        );

        for chapter in 1..=13 {
            let selected = lines
                .iter()
                .filter(|line| one_liner_filter_matches(line.chapter_number, chapter))
                .collect::<Vec<_>>();
            assert_eq!(selected.len(), 60, "Chapter {chapter} should show exactly 60 points");
            assert!(selected.iter().all(|line| line.chapter_number == chapter as u32));
        }
        assert!(!one_liner_filter_matches(1, 14));
    }

    #[test]
    fn quiz_filter_keeps_all_questions_in_order_and_supports_all_thirteen_chapters() {
        let questions = all_quiz_questions();
        let all = quiz_indices_for_filter(&questions, 0);
        assert_eq!(all, (0..questions.len()).collect::<Vec<_>>());

        for chapter in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13] {
            let filtered = quiz_indices_for_filter(&questions, chapter);
            assert!(!filtered.is_empty(), "chapter {chapter} should have MCQs");
            assert!(
                filtered
                    .iter()
                    .all(|index| questions[*index].chapter_number as i32 == chapter)
            );
        }
    }

    #[test]
    fn chapter_ten_quiz_filter_returns_all_fifteen_questions_in_order() {
        let questions = all_quiz_questions();
        let filtered = quiz_indices_for_filter(&questions, 10);
        assert_eq!(filtered.len(), 15);
        let numbers = filtered
            .iter()
            .map(|index| questions[*index].question_number)
            .collect::<Vec<_>>();
        assert_eq!(numbers, (1..=15).collect::<Vec<_>>());
    }

    #[test]
    fn chapters_eleven_through_thirteen_quiz_filters_return_every_question_in_order() {
        let questions = all_quiz_questions();
        for (chapter, expected_count) in [(11, 15), (12, 17), (13, 16)] {
            let filtered = quiz_indices_for_filter(&questions, chapter);
            assert_eq!(filtered.len(), expected_count, "wrong question count for Chapter {chapter}");
            let numbers = filtered
                .iter()
                .map(|index| questions[*index].question_number)
                .collect::<Vec<_>>();
            assert_eq!(numbers, (1..=expected_count).collect::<Vec<_>>());
        }
    }

    #[test]
    fn quiz_navigation_clamps_at_first_and_last_question() {
        assert_eq!(bounded_quiz_position(0, 4, -1), 0);
        assert_eq!(bounded_quiz_position(0, 4, 1), 1);
        assert_eq!(bounded_quiz_position(3, 4, 1), 3);
        assert_eq!(bounded_quiz_position(9, 4, -1), 2);
        assert_eq!(bounded_quiz_position(0, 0, 1), 0);
    }

    #[test]
    fn persistent_store_failure_is_disclosed_when_memory_fallback_is_used() {
        let directory = temporary_test_directory("storage-fallback");
        let database_path = directory.join("reader.sqlite3");
        std::fs::create_dir(&database_path).expect("create a directory at the database path");

        let (store, warning) = open_store(&database_path).expect("memory fallback should open");
        assert!(
            warning
                .as_deref()
                .is_some_and(|message| message.contains("will not persist"))
        );
        store
            .set_preference("test", "value")
            .expect("temporary store remains usable");

        std::fs::remove_dir_all(directory).expect("remove temporary test directory");
    }

    #[test]
    fn persistent_store_opens_without_a_fallback_warning() {
        let directory = temporary_test_directory("persistent-storage");
        let database_path = directory.join("reader.sqlite3");

        let (_store, warning) = open_store(&database_path).expect("persistent store should open");
        assert!(warning.is_none());

        std::fs::remove_dir_all(directory).expect("remove temporary test directory");
    }

    #[test]
    fn drawer_reopens_with_the_selected_heading_context_expanded() {
        let rows = vec![
            StudySectionRow {
                block_index: 10,
                parent_index: -1,
                level: 1,
                label: "2.1 Main section".into(),
                child_count: 2,
            },
            StudySectionRow {
                block_index: 11,
                parent_index: 10,
                level: 2,
                label: "2.1.1 First subsection".into(),
                child_count: 0,
            },
            StudySectionRow {
                block_index: 12,
                parent_index: 10,
                level: 2,
                label: "2.1.2 Second subsection".into(),
                child_count: 0,
            },
            StudySectionRow {
                block_index: 20,
                parent_index: -1,
                level: 1,
                label: "2.2 Standalone section".into(),
                child_count: 0,
            },
        ];

        assert_eq!(drawer_expanded_section_for_target(&rows, 10), 10);
        assert_eq!(drawer_expanded_section_for_target(&rows, 11), 10);
        assert_eq!(drawer_expanded_section_for_target(&rows, 12), 10);
        assert_eq!(drawer_expanded_section_for_target(&rows, 20), -1);
        assert_eq!(drawer_expanded_section_for_target(&rows, 99), -1);
    }

    #[test]
    fn global_drawer_index_keeps_each_heading_linked_to_its_source_chapter() {
        let chapters = chapters();
        let rows = drawer_section_rows(&chapters);
        let expected = chapters.iter().map(|chapter| {
            let blocks = format_study_body(chapter.body);
            chapter_section_rows(chapter.number, &blocks).len()
        }).sum::<usize>();

        assert_eq!(rows.len(), expected);
        for row in &rows {
            let chapter = chapters.get(row.chapter_index as usize)
                .expect("Drawer row references an existing chapter");
            let blocks = format_study_body(chapter.body);
            let target = blocks.get(row.block_index as usize)
                .expect("Drawer row references an existing content block");
            assert_eq!(target.text, row.label.to_string());

            if row.level == 2 {
                assert!(rows.iter().any(|parent| {
                    parent.chapter_index == row.chapter_index
                        && parent.block_index == row.parent_index
                        && parent.level == 1
                }), "Every subsection has a parent heading in the same chapter");
            }
        }
    }

    #[test]
    fn every_chapter_has_complete_numbered_section_navigation() {
        let chapters = chapters();
        assert_eq!(chapters.len(), 13);

        for chapter in chapters {
            let blocks = format_study_body(chapter.body);
            let rows = chapter_section_rows(chapter.number, &blocks);
            let expected = blocks
                .iter()
                .filter(|block| {
                    if block.kind != 3 && block.kind != 4 {
                        return false;
                    }
                    let token = block.text.split_whitespace().next().unwrap_or_default();
                    let parts: Vec<&str> = token.split('.').collect();
                    parts.len() >= 2
                        && parts[0].parse::<u32>().ok() == Some(chapter.number)
                        && parts.iter().all(|part| {
                            !part.is_empty()
                                && part.chars().all(|character| character.is_ascii_digit())
                        })
                })
                .count();

            assert_eq!(rows.len(), expected, "Chapter {} has an incomplete contents index", chapter.number);
            assert!(!rows.is_empty(), "Chapter {} has no indexed headings", chapter.number);
            assert!(rows.iter().all(|row| row.level == 1 || row.level == 2),
                "Chapter {} has a hierarchy deeper than the current UI supports", chapter.number);

            for row in &rows {
                let target = blocks.get(row.block_index as usize)
                    .expect("Every navigation row points to a content block");
                assert_eq!(target.text, row.label.to_string());

                if row.level == 1 {
                    assert_eq!(row.parent_index, -1);
                } else {
                    let parent = rows.iter().find(|candidate| candidate.block_index == row.parent_index)
                        .expect("Every subsection has a parent heading");
                    assert_eq!(parent.level, 1);
                }

                let actual_children = rows.iter()
                    .filter(|candidate| candidate.parent_index == row.block_index)
                    .count() as i32;
                assert_eq!(row.child_count, actual_children);
            }
        }
    }

    #[test]
    fn chapters_two_and_three_mcqs_are_available_in_the_quiz_filter_while_short_answers_remain() {
        let questions = all_quiz_questions();
        let chapter_two = quiz_indices_for_filter(&questions, 2);
        assert_eq!(chapter_two.len(), 18);
        assert!(chapter_two.iter().all(|index| questions[*index].chapter_number == 2));
        let chapter_three = quiz_indices_for_filter(&questions, 3);
        assert_eq!(chapter_three.len(), 20);
        assert!(chapter_three.iter().all(|index| questions[*index].chapter_number == 3));
        assert_eq!(quiz_indices_for_filter(&questions, 0).len(), questions.len());
    }

    #[test]
    fn chapter_two_keeps_its_verified_section_and_stem_cell_hierarchy() {
        let chapter = chapters().into_iter().find(|chapter| chapter.number == 2)
            .expect("Chapter 2 is embedded");
        let blocks = format_study_body(chapter.body);
        let rows = chapter_section_rows(2, &blocks);

        assert_eq!(rows.iter().filter(|row| row.level == 1).count(), 10);
        assert_eq!(rows.iter().filter(|row| row.level == 2).count(), 64);
        let stem_cells = rows.iter().find(|row| row.label.to_string().starts_with("2.8 "))
            .expect("Stem-cell section is indexed");
        assert_eq!(stem_cells.child_count, 20);
        let first_stem_cell_subsection = rows.iter()
            .find(|row| row.label.to_string().starts_with("2.8.1 "))
            .expect("First stem-cell subsection is indexed");
        assert_eq!(first_stem_cell_subsection.parent_index, stem_cells.block_index);
        assert!(rows.iter().any(|row| row.label.to_string().starts_with("2.10.15 ")));
    }

    #[test]
    fn chapter_one_subsections_are_classified_and_indexed_consistently() {
        let chapter = chapters().into_iter().find(|chapter| chapter.number == 1)
            .expect("Chapter 1 is embedded");
        let blocks = format_study_body(chapter.body);
        let rows = chapter_section_rows(1, &blocks);

        assert_eq!(rows.iter().filter(|row| row.level == 1).count(), 4);
        assert_eq!(rows.iter().filter(|row| row.level == 2).count(), 44);
        let subsection = blocks.iter().find(|block| block.text.starts_with("1.1.1 "))
            .expect("Chapter 1 first subsection exists");
        assert_eq!(subsection.kind, 4);
    }

    #[test]
    fn chapters_four_and_five_show_flat_sections_without_fake_subsections() {
        for (number, expected_sections) in [(4, 34), (5, 28)] {
            let chapter = chapters().into_iter().find(|chapter| chapter.number == number)
                .expect("Chapter is embedded");
            let blocks = format_study_body(chapter.body);
            let rows = chapter_section_rows(number, &blocks);
            assert_eq!(rows.len(), expected_sections);
            assert!(rows.iter().all(|row| row.level == 1));
            assert!(rows.iter().all(|row| row.child_count == 0));
        }
    }
}
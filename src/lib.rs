pub mod book;
pub mod content;
pub mod storage;

use book::{BookManifest, BookPage};
use content::{StudyChapter, chapters, format_study_body, mcqs, one_liners, search_documents};
use slint::{ComponentHandle, Image, ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;
use storage::{LocalStore, SearchHit, StudySearchHit};

#[cfg(target_os = "android")]
use std::path::Path;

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
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(items)))
}

fn chapter_rows(chapters: &[StudyChapter]) -> ModelRc<ChapterRow> {
    model(
        chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| ChapterRow {
                number: format!("{:02}", chapter.number).into(),
                title: chapter.title.into(),
                subtitle: chapter.subtitle.into(),
                index: index as i32,
            })
            .collect(),
    )
}

fn one_liner_groups() -> ModelRc<OneLinerGroup> {
    let mut grouped = BTreeMap::<u32, (String, Vec<content::OneLiner>)>::new();

    for line in one_liners() {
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

fn mcq_rows() -> ModelRc<McqRow> {
    model(
        mcqs()
            .into_iter()
            .map(|question| McqRow {
                chapter_number: question.chapter_number as i32,
                chapter_label: format!("CH {:02}", question.chapter_number).into(),
                topic: question.topic.into(),
                question: question.question.into(),
                option_a: question.options[0].clone().into(),
                option_b: question.options[1].clone().into(),
                option_c: question.options[2].clone().into(),
                option_d: question.options[3].clone().into(),
                correct_option: question.correct_option as i32,
                correct_answer: question.options[question.correct_option].clone().into(),
                explanation: question.explanation.into(),
            })
            .collect(),
    )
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
        let blocks = format_study_body(chapter.body)
            .into_iter()
            .map(|block| StudyBlock {
                kind: block.kind,
                text: block.text.into(),
                detail: block.detail.into(),
            })
            .collect();
        ui.set_study_blocks(model(blocks));
        navigate_to(ui, state, "study");
    }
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
            state_ref.book_dir.clone(),
            page_label(manifest, &page),
        )
    };

    let (page, index, book_dir, label) = page_context;
    let image = page
        .image
        .as_ref()
        .map(|relative_path| book_dir.join(relative_path))
        .filter(|path| path.is_file())
        .and_then(|path| Image::load_from_path(&path).ok());

    ui.set_page_label(label.into());
    ui.set_page_text(page.text.clone().into());
    ui.set_has_page_image(image.is_some());
    ui.set_page_image(image.unwrap_or_default());
    navigate_to(ui, state, "reader");

    {
        let mut state_ref = state.borrow_mut();
        state_ref.current_source_id = Some(page.source_id.clone());
        state_ref.current_page_id = Some(page.id.clone());
        state_ref.current_page_index = index;
        state_ref.resume_page_id = Some(page.id.clone());
        let _ = state_ref
            .store
            .save_reading_position(&page.source_id, &page.id);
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

    let (study_hits, page_hits, chapters, manifest) = {
        let state_ref = state.borrow();
        (
            state_ref.store.search_study(query, 12).unwrap_or_default(),
            state_ref.store.search(query, 12).unwrap_or_default(),
            state_ref.chapters.clone(),
            state_ref.manifest.clone(),
        )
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
    let (bookmarks, chapters, manifest) = {
        let state_ref = state.borrow();
        (
            state_ref.store.bookmarks().unwrap_or_default(),
            state_ref.chapters.clone(),
            state_ref.manifest.clone(),
        )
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
            ui.set_app_status("Bookmark saved".into());
            refresh_bookmarks(ui, state);
        } else {
            ui.set_app_status("Could not save bookmark".into());
        }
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
        ui.set_app_status("No original-page reading position saved yet".into());
    }
}

fn run_app(data_dir: PathBuf, book_dir: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(&data_dir)?;

    let database_path = data_dir.join("reader.sqlite3");
    let mut store = LocalStore::open(&database_path).or_else(|_| LocalStore::in_memory())?;
    let study_chapters = chapters();
    let study_documents = search_documents(&study_chapters);
    store.rebuild_study_index(&study_documents)?;

    let manifest_path = book_dir.join("manifest.json");
    let manifest = BookManifest::load(&manifest_path).ok();
    if let Some(manifest) = manifest.as_ref() {
        store.rebuild_search_index(manifest)?;
    }

    let resume_page_id = store
        .last_reading_position()
        .ok()
        .flatten()
        .map(|(_source_id, page_id)| page_id)
        .filter(|page_id| {
            manifest
                .as_ref()
                .is_some_and(|book| book.page(page_id).is_some())
        });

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
    }));

    let ui = AppWindow::new()?;
    let (saved_dark_mode, saved_font_size, saved_palette) = {
        let state_ref = state.borrow();
        let dark_mode = state_ref.store.preference("dark_mode").ok().flatten()
            .as_deref() == Some("true");
        let font_size = state_ref.store.preference("reading_font_size").ok().flatten()
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|value| (12..=24).contains(value))
            .unwrap_or(16);
        let palette = state_ref.store.preference("color_palette").ok().flatten()
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|value| (0..=2).contains(value))
            .unwrap_or(0);
        (dark_mode, font_size, palette)
    };
    ui.set_dark_mode(saved_dark_mode);
    ui.set_reading_font_size(saved_font_size);
    ui.set_color_palette(saved_palette);
    let chapter_list = state.borrow().chapters.clone();
    ui.set_chapters(chapter_rows(&chapter_list));
    ui.set_one_liner_groups(one_liner_groups());
    ui.set_mcq_questions(mcq_rows());
    ui.set_app_status(status.into());
    ui.set_search_results(model(Vec::<SearchRow>::new()));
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

    let state_for_theme = state.clone();
    ui.on_dark_mode_changed(move |enabled| {
        let _ = state_for_theme.borrow().store.set_preference(
            "dark_mode",
            if enabled { "true" } else { "false" },
        );
    });

    let state_for_palette = state.clone();
    ui.on_palette_changed(move |palette| {
        let value = palette.clamp(0, 2);
        let _ = state_for_palette.borrow().store.set_preference(
            "color_palette",
            &value.to_string(),
        );
    });

    let state_for_font = state.clone();
    ui.on_font_size_changed(move |size| {
        let _ = state_for_font.borrow().store.set_preference(
            "reading_font_size",
            &size.to_string(),
        );
    });

    let weak = ui.as_weak();
    let state_for_chapter = state.clone();
    ui.on_select_chapter(move |index| {
        if let Some(ui) = weak.upgrade() {
            select_chapter(&ui, &state_for_chapter, index.max(0) as usize);
        }
    });

    let weak = ui.as_weak();
    let state_for_search = state.clone();
    ui.on_search_request(move |query| {
        if let Some(ui) = weak.upgrade() {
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

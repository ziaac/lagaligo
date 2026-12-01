//! The pages of a manuscript volume: `index.json` and, for each page, its Page file, its verses file and its scan.
//!
//! The index lists every page in order with a status: `ok` (a Page file with the edition text) or `no_text` (the scan only,
//! with the reason why there is no text). Every page of the index is checked at start: the files exist, the Page file passes the
//! validator (boxes inside the image, the size of the image as stated), the verses refer to lines that exist, and the SHA-256
//! of every scan is recorded. A page with a problem is kept in the list as invalid, so that nothing is dropped without a word.
//! A folder without `index.json` holds one Page file (the fixtures of the tests). It is read as a volume of one page.
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::manuscript::{self, LoadResult, LoadedPage, Problem, Severity};

pub const INDEX_FILE: &str = "index.json";
/// More pages than this is not a volume of this manuscript.
pub const MAX_PAGES: usize = 400;

/// A scan without a Page file: its place on disk, its hash and its size, read at start.
#[derive(Debug, Clone)]
pub struct Scan {
    pub path: PathBuf,
    pub sha256: String,
    pub content_type: &'static str,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub enum PageContent {
    /// The Page file with the edition text, valid.
    Text(Box<LoadedPage>),
    /// The scan only. `reason` says why there is no text, as the index states it.
    NoText { reason: String, scan: Scan },
    /// The page could not be used. Every problem is listed.
    Invalid(Vec<Problem>),
}

#[derive(Debug, Clone)]
pub struct VolumePage {
    /// The number of the page in the volume, from 1.
    pub n: u32,
    pub page_id: String,
    /// Whether a person compared the lines of the page with the scan (the index and the Page file agree on it).
    pub checked: bool,
    pub content: PageContent,
}

#[derive(Debug, Clone)]
pub enum Volume {
    /// No index and no Page file in the folder.
    Absent { reason: String },
    /// The index itself is not usable. Every problem is listed.
    Invalid(Vec<Problem>),
    Valid { pages: Vec<VolumePage>, problems: Vec<Problem> },
}

impl Volume {
    /// `ok` when at least one page has text, `absent` or `invalid` otherwise.
    pub fn status(&self) -> &'static str {
        match self {
            Volume::Absent { .. } => "absent",
            Volume::Invalid(_) => "invalid",
            Volume::Valid { pages, .. } => {
                if pages.iter().any(|p| matches!(p.content, PageContent::Text(_))) { "ok" } else { "invalid" }
            }
        }
    }

    pub fn pages(&self) -> &[VolumePage] {
        match self {
            Volume::Valid { pages, .. } => pages,
            _ => &[],
        }
    }

    pub fn page(&self, page_id: &str) -> Option<&VolumePage> {
        self.pages().iter().find(|p| p.page_id == page_id)
    }

    /// The page with text of this id, if it has text and is valid.
    pub fn text_page(&self, page_id: &str) -> Option<&LoadedPage> {
        match &self.page(page_id)?.content {
            PageContent::Text(loaded) => Some(loaded),
            _ => None,
        }
    }

    /// The first page with text: the page that the health check names.
    pub fn first_text_page(&self) -> Option<&LoadedPage> {
        self.pages().iter().find_map(|p| match &p.content {
            PageContent::Text(loaded) => Some(loaded.as_ref()),
            _ => None,
        })
    }
}

/// One page as a volume, for a folder without an index. The page counts as checked only when its file says so.
impl From<LoadResult> for Volume {
    fn from(result: LoadResult) -> Volume {
        match result {
            LoadResult::Absent { reason } => Volume::Absent { reason },
            LoadResult::Invalid(problems) => Volume::Invalid(problems),
            LoadResult::Valid(loaded) => {
                let page = VolumePage { n: 1, page_id: loaded.page.page_id.clone(), checked: loaded.checked(), content: PageContent::Text(loaded) };
                Volume::Valid { pages: vec![page], problems: Vec::new() }
            }
        }
    }
}

fn problem(path: &str, code: &'static str, message: impl Into<String>) -> Problem {
    Problem { severity: Severity::Error, path: path.to_string(), code, message: message.into() }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    format_version: u8,
    volume: u32,
    manuscript: String,
    #[allow(dead_code)]
    scan_offset: i64,
    #[allow(dead_code)]
    produced_by: String,
    #[allow(dead_code)]
    produced_on: String,
    pages: Vec<IndexPage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IndexPage {
    status: String,
    n: u32,
    page_id: String,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    verses_file: Option<String>,
    image: String,
    checked: bool,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    lines: Option<u32>,
    #[serde(default)]
    verses: Option<u32>,
    #[serde(default)]
    #[allow(dead_code)]
    syllables: Option<u32>,
    #[serde(default)]
    #[allow(dead_code)]
    syllables_per_line: Option<f64>,
    #[serde(default)]
    #[allow(dead_code)]
    warning: Option<String>,
}

/// A file name of the index: a plain name in the folder, never a path.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
}

fn read_scan(dir: &Path, name: &str) -> Result<Scan, String> {
    let path = dir.join(name);
    let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
    if bytes.len() as u64 > manuscript::MAX_IMAGE_BYTES {
        return Err(format!("{name} is {} bytes, the limit is {}", bytes.len(), manuscript::MAX_IMAGE_BYTES));
    }
    let size = imagesize::blob_size(&bytes).map_err(|e| format!("{name}: the size could not be read: {e}"))?;
    Ok(Scan {
        sha256: manuscript::sha256_hex(&bytes),
        content_type: manuscript::image_type_of(&bytes),
        width: size.width as u32,
        height: size.height as u32,
        path,
    })
}

/// Loads a volume from a folder with `index.json`, or one Page file from a folder without it.
pub fn load(dir: &Path) -> Volume {
    let index_path = dir.join(INDEX_FILE);
    if !index_path.exists() {
        return manuscript::load(dir).into();
    }
    let index: Index = match std::fs::read(&index_path).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())) {
        Ok(index) => index,
        Err(error) => return Volume::Invalid(vec![problem(INDEX_FILE, "invalid_index", error)]),
    };
    let mut fatal = Vec::new();
    if index.format_version != 1 {
        fatal.push(problem("format_version", "unsupported_version", "the index must be format version 1"));
    }
    if index.pages.is_empty() || index.pages.len() > MAX_PAGES {
        fatal.push(problem("pages", "invalid_page_count", format!("1 to {MAX_PAGES} pages, found {}", index.pages.len())));
    }
    if index.manuscript.trim().is_empty() || index.volume == 0 {
        fatal.push(problem("", "invalid_index", "the index names the manuscript and its volume"));
    }
    let mut ids = HashSet::new();
    for (i, entry) in index.pages.iter().enumerate() {
        let path = format!("pages[{i}]");
        if entry.n as usize != i + 1 {
            fatal.push(problem(&format!("{path}.n"), "page_out_of_order", format!("expected page {}, found {}", i + 1, entry.n)));
        }
        if !ids.insert(entry.page_id.clone()) {
            fatal.push(problem(&format!("{path}.page_id"), "duplicate_id", "page ids must be unique"));
        }
        for name in [Some(&entry.image), entry.file.as_ref(), entry.verses_file.as_ref()].into_iter().flatten() {
            if !plain_name(name) {
                fatal.push(problem(&path, "invalid_file_name", format!("{name} is not a plain file name")));
            }
        }
    }
    if !fatal.is_empty() {
        return Volume::Invalid(fatal);
    }

    let mut problems = Vec::new();
    let mut pages = Vec::with_capacity(index.pages.len());
    for entry in &index.pages {
        let at = format!("page {}", entry.n);
        let content = match entry.status.as_str() {
            "ok" => load_text_page(dir, entry, &at),
            "no_text" => match (&entry.reason, read_scan(dir, &entry.image)) {
                (Some(reason), Ok(scan)) if !reason.trim().is_empty() => PageContent::NoText { reason: reason.clone(), scan },
                (_, Err(error)) => PageContent::Invalid(vec![problem(&at, "image_file_missing", error)]),
                _ => PageContent::Invalid(vec![problem(&at, "missing_field", "a page without text needs a reason")]),
            },
            other => PageContent::Invalid(vec![problem(&at, "invalid_status", format!("{other} is not ok or no_text"))]),
        };
        if let PageContent::Invalid(list) = &content {
            for p in list {
                problems.push(Problem { severity: p.severity, path: format!("{at}: {}", p.path), code: p.code, message: p.message.clone() });
            }
        }
        pages.push(VolumePage { n: entry.n, page_id: entry.page_id.clone(), checked: entry.checked, content });
    }
    Volume::Valid { pages, problems }
}

fn load_text_page(dir: &Path, entry: &IndexPage, at: &str) -> PageContent {
    let Some(file) = &entry.file else { return PageContent::Invalid(vec![problem(at, "missing_field", "a page with text needs its file")]) };
    let loaded = match manuscript::load_file(dir, &dir.join(file)) {
        LoadResult::Valid(loaded) => loaded,
        LoadResult::Invalid(problems) => return PageContent::Invalid(problems),
        LoadResult::Absent { reason } => return PageContent::Invalid(vec![problem(at, "page_file_missing", reason)]),
    };
    let mut wrong = Vec::new();
    if loaded.page.page_id != entry.page_id {
        wrong.push(problem(at, "page_id_mismatch", format!("the index says {}, the Page file says {}", entry.page_id, loaded.page.page_id)));
    }
    if loaded.page.image.file != entry.image {
        wrong.push(problem(at, "image_mismatch", format!("the index says {}, the Page file says {}", entry.image, loaded.page.image.file)));
    }
    if loaded.checked() != entry.checked {
        wrong.push(problem(at, "checked_mismatch", "the index and the Page file do not agree whether the page was checked"));
    }
    if entry.lines.is_some_and(|n| n as usize != loaded.page.lines.len()) {
        wrong.push(problem(at, "line_count_mismatch", format!("the index says {:?} lines, the Page file has {}", entry.lines, loaded.page.lines.len())));
    }
    match (&entry.verses_file, &loaded.verses) {
        (Some(name), crate::verses::VersesState::Valid(verses)) => {
            // The verses file sits next to the Page file as `<stem>.verses.json`. Another name would not be read.
            let expected = format!("{}{}", Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or(""), crate::verses::SUFFIX);
            if name != &expected {
                wrong.push(problem(at, "verses_file_name", format!("the verses file must be {expected}, the index says {name}")));
            }
            if entry.verses.is_some_and(|n| n as usize != verses.verses.len()) {
                wrong.push(problem(at, "verse_count_mismatch", format!("the index says {:?} verses, the file has {}", entry.verses, verses.verses.len())));
            }
        }
        (Some(name), crate::verses::VersesState::Invalid(list)) => {
            for p in list {
                wrong.push(Problem { severity: p.severity, path: format!("{name}: {}", p.path), code: p.code, message: p.message.clone() });
            }
        }
        (Some(name), crate::verses::VersesState::Absent) => wrong.push(problem(at, "verses_file_missing", format!("{name} was not found"))),
        (None, _) => {}
    }
    if wrong.iter().any(|p| p.severity == Severity::Error) { PageContent::Invalid(wrong) } else { PageContent::Text(loaded) }
}

/// The numbers of a volume for the log and the validator: pages with text, without text, invalid, checked.
pub fn counts(volume: &Volume) -> (usize, usize, usize, usize) {
    let pages = volume.pages();
    let text = pages.iter().filter(|p| matches!(p.content, PageContent::Text(_))).count();
    let no_text = pages.iter().filter(|p| matches!(p.content, PageContent::NoText { .. })).count();
    let invalid = pages.iter().filter(|p| matches!(p.content, PageContent::Invalid(_))).count();
    let checked = pages.iter().filter(|p| p.checked).count();
    (text, no_text, invalid, checked)
}


//! The English of the verses: a machine translation of the Indonesian translation of the 2017 edition, one file per page
//! (`<page_id>.verses.en.json`, made with `scripts/verses-en/build-page.ps1`). It is not part of the edition and no person
//! has checked it, so the frontend shows it as flagged, with its method.
//!
//! Each verse stores the Indonesian it was made from. A file is used only when that Indonesian equals the verses that the
//! page serves, verse by verse, so that an English text never stands beside a verse it was not made from. A file with any
//! problem is not used at all, and the page shows the Indonesian alone. Every problem is logged at start.
use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::verses::{MAX_METHOD_CHARS, MAX_VERSE_CHARS, Verses, VersesState};
use crate::volume::Volume;
/// The end of the name of an English file.
pub const SUFFIX: &str = ".verses.en.json";
const EM_DASH: char = '\u{2014}';
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileTitle {
    pub id: String,
    pub en: String,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileVerse {
    pub n: u32,
    pub id: String,
    pub en: String,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnglishFile {
    pub format_version: u8,
    pub page_id: String,
    pub method: String,
    pub title: Option<FileTitle>,
    pub verses: Vec<FileVerse>,
}
/// One verse as served: its number and its English.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnglishVerse {
    pub n: u32,
    pub en: String,
}
/// The English of one page as served next to its verses.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct English {
    pub method: String,
    pub title: Option<String>,
    pub verses: Vec<EnglishVerse>,
}
/// What was found in the folder: the usable pages, and one line per problem (file name and reason).
#[derive(Debug, Clone, Default)]
pub struct EnglishState {
    pub pages: HashMap<String, English>,
    pub problems: Vec<String>,
}
impl EnglishState {
    pub fn get(&self, page_id: &str) -> Option<&English> {
        self.pages.get(page_id)
    }
}
fn bad_text(text: &str, max: usize) -> Option<&'static str> {
    if text.trim().is_empty() {
        Some("the text is empty")
    } else if text.chars().count() > max {
        Some("the text is too long")
    } else if text.chars().any(char::is_control) {
        Some("the text has a control character")
    } else if text.contains(EM_DASH) {
        Some("the text has an em dash")
    } else {
        None
    }
}
/// Checks an English file against the verses that the page serves. Returns every problem; empty means usable.
pub fn check(file: &EnglishFile, page_id: &str, verses: &Verses) -> Vec<String> {
    let mut out = Vec::new();
    if file.format_version != 1 {
        out.push(format!("format version {} is not known, expected 1", file.format_version));
    }
    if file.page_id != page_id {
        out.push(format!("page id {} is not the page {page_id} of the file name", file.page_id));
    }
    if let Some(why) = bad_text(&file.method, MAX_METHOD_CHARS) {
        out.push(format!("method: {why}"));
    }
    match (&file.title, &verses.title) {
        (Some(title), Some(source)) => {
            if title.id != source.id {
                out.push("title: the Indonesian is not the title that the page serves".to_string());
            }
            if let Some(why) = bad_text(&title.en, MAX_VERSE_CHARS) {
                out.push(format!("title: {why}"));
            }
        }
        (None, None) => {}
        (Some(_), None) => out.push("title: the page has no title".to_string()),
        (None, Some(_)) => out.push("title: the page has a title, and the file has none".to_string()),
    }
    if file.verses.len() != verses.verses.len() {
        out.push(format!("{} verses, the page serves {}", file.verses.len(), verses.verses.len()));
    }
    for (i, (verse, source)) in file.verses.iter().zip(&verses.verses).enumerate() {
        if verse.n != source.n || verse.n != i as u32 + 1 {
            out.push(format!("verses[{i}]: number {} where {} is expected", verse.n, source.n));
        }
        if verse.id != source.id {
            out.push(format!("verse {}: the Indonesian is not the verse that the page serves", source.n));
        }
        if let Some(why) = bad_text(&verse.en, MAX_VERSE_CHARS) {
            out.push(format!("verse {}: {why}", source.n));
        }
    }
    out
}
/// Reads one English file. The English is returned only when there is no problem.
pub fn parse(bytes: &[u8], page_id: &str, verses: &Verses) -> Result<English, Vec<String>> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(vec!["the file must be UTF-8 without a byte order mark".to_string()]);
    }
    let file: EnglishFile = serde_json::from_slice(bytes).map_err(|e| vec![format!("not a valid English file: {e}")])?;
    let problems = check(&file, page_id, verses);
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(English {
        method: file.method,
        title: file.title.map(|t| t.en),
        verses: file.verses.into_iter().map(|v| EnglishVerse { n: v.n, en: v.en }).collect(),
    })
}
/// Reads every English file of a folder and keeps those that match a page with verses. A missing folder gives an empty
/// state with one problem, so that the log says why no page has English.
pub fn load(dir: &Path, volume: &Volume) -> EnglishState {
    let mut state = EnglishState::default();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            state.problems.push(format!("{}: {e}", dir.display()));
            return state;
        }
    };
    let mut names: Vec<String> = entries.filter_map(|e| e.ok()).filter_map(|e| e.file_name().to_str().map(str::to_string)).filter(|n| n.ends_with(SUFFIX)).collect();
    names.sort();
    for name in names {
        let page_id = name.trim_end_matches(SUFFIX).to_string();
        let verses = match volume.text_page(&page_id).map(|p| &p.verses) {
            Some(VersesState::Valid(verses)) => verses,
            Some(_) => {
                state.problems.push(format!("{name}: the page has no usable verses"));
                continue;
            }
            None => {
                state.problems.push(format!("{name}: no page with text has the id {page_id}"));
                continue;
            }
        };
        match std::fs::read(dir.join(&name)) {
            Ok(bytes) => match parse(&bytes, &page_id, verses) {
                Ok(english) => {
                    state.pages.insert(page_id, english);
                }
                Err(problems) => state.problems.extend(problems.into_iter().map(|p| format!("{name}: {p}"))),
            },
            Err(e) => state.problems.push(format!("{name}: {e}")),
        }
    }
    state
}

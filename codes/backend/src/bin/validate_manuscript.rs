//! Validates the manuscript in a folder (a volume with `index.json`, or one Page file) and prints every problem and warning.
//! Usage: validate_manuscript <folder>   (exit code 0 when there is no error, 1 otherwise)
use std::path::Path;
use std::process::ExitCode;

use lagaligo_backend::verses::VersesState;
use lagaligo_backend::volume::{self, PageContent, Volume};

fn main() -> ExitCode {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: validate_manuscript <folder>");
        return ExitCode::from(2);
    };
    let loaded = volume::load(Path::new(&folder));
    let pages = match &loaded {
        Volume::Absent { reason } => {
            println!("ABSENT: {reason}");
            return ExitCode::from(1);
        }
        Volume::Invalid(problems) => {
            println!("INVALID index: {} problem(s)", problems.len());
            for problem in problems {
                println!("  {problem}");
            }
            return ExitCode::from(1);
        }
        Volume::Valid { pages, .. } => pages,
    };
    let mut failed = 0;
    let mut warnings = 0;
    for page in pages {
        match &page.content {
            PageContent::Text(loaded) => {
                let p = &loaded.page;
                let verses = match &loaded.verses {
                    VersesState::Valid(v) => format!("{} verses", v.verses.len()),
                    VersesState::Absent => "no verses file".to_string(),
                    VersesState::Invalid(problems) => format!("verses INVALID ({} problems)", problems.len()),
                };
                println!(
                    "OK   page {:>3} {} checked={} lines={} words={} {} image {} sha256 {}",
                    page.n, p.page_id, page.checked, p.lines.len(), p.word_count(), verses, p.image.file, loaded.image_sha256
                );
                for warning in &loaded.warnings {
                    warnings += 1;
                    println!("       {warning}");
                }
            }
            PageContent::NoText { reason, scan } => {
                println!("NOTX page {:>3} {} scan {}x{} sha256 {} reason: {reason}", page.n, page.page_id, scan.width, scan.height, scan.sha256);
            }
            PageContent::Invalid(problems) => {
                failed += 1;
                println!("FAIL page {:>3} {}: {} problem(s)", page.n, page.page_id, problems.len());
                for problem in problems {
                    println!("       {problem}");
                }
            }
        }
    }
    let (text, no_text, invalid, checked) = volume::counts(&loaded);
    println!("{} pages: {text} with text, {no_text} without text, {invalid} invalid, {checked} checked, {warnings} warning(s)", pages.len());
    if failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

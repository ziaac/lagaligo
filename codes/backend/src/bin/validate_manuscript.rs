//! Validates the Page file in a folder and prints every problem and warning.
//! Usage: validate_manuscript <folder>   (exit code 0 when there is no error, 1 otherwise)

use std::path::Path;
use std::process::ExitCode;

use lagaligo_backend::manuscript::{self, LoadResult, WordKind};
use lagaligo_backend::verses::VersesState;

fn main() -> ExitCode {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: validate_manuscript <folder>");
        return ExitCode::from(2);
    };
    match manuscript::load(Path::new(&folder)) {
        LoadResult::Absent { reason } => {
            println!("ABSENT: {reason}");
            ExitCode::from(1)
        }
        LoadResult::Invalid(problems) => {
            println!("INVALID: {} problem(s)", problems.len());
            for problem in &problems {
                println!("  {problem}");
            }
            ExitCode::from(1)
        }
        LoadResult::Valid(loaded) => {
            let page = &loaded.page;
            let words = page
                .lines
                .iter()
                .flat_map(|line| &line.words)
                .filter(|word| word.kind == WordKind::Word)
                .count();
            println!(
                "OK: page {} (format {}), {} lines, {} words, {} marks, image sha256 {}",
                page.page_id,
                page.format_version,
                page.lines.len(),
                words,
                page.mark_count(),
                loaded.image_sha256
            );
            println!("{} warning(s)", loaded.warnings.len());
            for warning in &loaded.warnings {
                println!("  {warning}");
            }
            match &loaded.verses {
                VersesState::Valid(v) => {
                    println!("OK: verses of {}: {} verses, title on line {}", v.page_id, v.verses.len(), v.title.line);
                    ExitCode::SUCCESS
                }
                VersesState::Absent => {
                    println!("WARNING: no verses file next to the Page file");
                    ExitCode::SUCCESS
                }
                VersesState::Invalid(problems) => {
                    println!("INVALID verses file: {} problem(s)", problems.len());
                    for problem in problems {
                        println!("  {problem}");
                    }
                    ExitCode::from(1)
                }
            }
        }
    }
}

use anyhow::{Context, Result, bail};
use regex::{Regex, RegexBuilder};
use std::fs;
use std::path::Path;

fn search_file(
    path: &Path,
    search_text: &str,
    max_lines: usize,
    found_lines: &mut usize,
    ignore_case: bool,
    count_only: bool,
    regex: Option<&Regex>,
) -> Result<()> {
    let text = fs::read_to_string(path).context("Could not read file")?;
    let mut file_matches = 0;

    for (index, line) in text.lines().enumerate() {
        if *found_lines >= max_lines {
            break;
        }

        let found = if let Some(regex) = regex {
            regex.is_match(line)
        } else if ignore_case {
            line.to_lowercase().contains(&search_text.to_lowercase())
        } else {
            line.contains(search_text)
        };

        if found {
            *found_lines += 1;
            file_matches += 1;

            if !count_only {
                println!("{}:{}: {}", path.display(), index + 1, line);
            }
        }
    }

    if count_only {
        println!("{}: {}", path.display(), file_matches);
    }

    Ok(())
}

fn search_directory(
    path: &Path,
    search_text: &str,
    max_lines: usize,
    found_lines: &mut usize,
    ignore_case: bool,
    count_only: bool,
    regex: Option<&Regex>,
) -> Result<()> {
    for entry in fs::read_dir(path).context("Could not read directory")? {
        if *found_lines >= max_lines {
            break;
        }

        let entry = entry?;
        let entry_path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            search_directory(
                &entry_path,
                search_text,
                max_lines,
                found_lines,
                ignore_case,
                count_only,
                regex,
            )?;
        } else if file_type.is_file()
            && let Err(error) = search_file(
                &entry_path,
                search_text,
                max_lines,
                found_lines,
                ignore_case,
                count_only,
                regex,
            )
        {
            eprintln!("Error in {}: {error}", entry_path.display());
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        bail!("Usage: cargo run -- <text> <directory> [options]");
    }

    let search_text = &args[1];
    let directory = Path::new(&args[2]);

    if !directory.is_dir() {
        bail!("Invalid directory: {}", directory.display());
    }

    let mut max_lines = usize::MAX;
    let mut ignore_case = false;
    let mut count_only = false;
    let mut use_regex = false;

    let mut i = 3;

    while i < args.len() {
        match args[i].as_str() {
            "--max-lines" => {
                if i + 1 >= args.len() {
                    bail!("Missing number for --max-lines");
                }

                max_lines = args[i + 1]
                    .parse::<usize>()
                    .context("Invalid number for --max-lines")?;

                i += 2;
            }
            "--ignore-case" => {
                ignore_case = true;
                i += 1;
            }
            "--count-only" => {
                count_only = true;
                i += 1;
            }
            "--regex" => {
                use_regex = true;
                i += 1;
            }
            _ => {
                bail!("Unknown option: {}", args[i]);
            }
        }
    }

    let regex = if use_regex {
        if ignore_case {
            Some(
                RegexBuilder::new(search_text)
                    .case_insensitive(true)
                    .build()
                    .context("Invalid regex pattern")?,
            )
        } else {
            Some(Regex::new(search_text).context("Invalid regex pattern")?)
        }
    } else {
        None
    };

    let mut found_lines = 0;

    search_directory(
        directory,
        search_text,
        max_lines,
        &mut found_lines,
        ignore_case,
        count_only,
        regex.as_ref(),
    )?;

    Ok(())
}

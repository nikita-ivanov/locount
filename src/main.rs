use locount::Language;
use locount::args::{CountMode, parse_args};
use locount::count::{Counts, count_lines_exact, count_lines_fast};
use locount::discovery::list_files;
use locount::language::languages;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::{path::PathBuf, thread};

fn main() {
    let Ok(args) = parse_args(std::env::args().skip(1)) else {
        eprintln!("Failed to parse CLI arguments");
        std::process::exit(1);
    };

    let count_lines: fn(&str, &Language) -> Counts = match args.count_mode {
        CountMode::Fast => count_lines_fast,
        CountMode::Exact => count_lines_exact,
    };

    let paths = list_files(&args.path, args.extension.as_deref(), &args.exclude_dirs);
    let num_files = paths.len();
    println!("Files: {num_files}");

    let num_cores = match std::thread::available_parallelism() {
        Ok(res) => res.get(),
        Err(_) => 1,
    };

    let chunk_size = (num_files / num_cores).max(num_cores);
    let chunks: Vec<Vec<(PathBuf, OsString)>> =
        paths.chunks(chunk_size).map(|c| c.to_vec()).collect();

    let mut threads = Vec::with_capacity(chunks.len());

    for chunk in chunks {
        let handle = thread::spawn(move || {
            let langs = languages();
            count_in_files(&chunk, langs, count_lines)
        });

        threads.push(handle);
    }

    let mut counts_by_extension: HashMap<OsString, (Counts, usize)> = HashMap::new();
    for thread in threads {
        let result = thread.join().unwrap();

        for (extension, count_tuple) in result {
            counts_by_extension
                .entry(extension)
                .and_modify(|c| *c = (c.0.add(&count_tuple.0), c.1 + count_tuple.1))
                .or_insert(count_tuple);
        }
    }

    let mut counts_vec = counts_by_extension.iter().collect::<Vec<_>>();

    // sort by total line counts
    counts_vec.sort_by_key(|k| k.1.0.total());

    print_results(&counts_vec);
}

fn print_results(results: &[(&OsString, &(Counts, usize))]) {
    println!(
        "{:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10}",
        "", "Files", "Total", "Code", "Comments", "Empty", "Code %", "Comments %", "Empty %"
    );

    println!("{}", "-".repeat(111));

    for (extension, count_tuple) in results {
        let count = &count_tuple.0;
        let total = count.total();
        let percent_code = (count.code as f64) / (total as f64) * 100.0;
        let percent_comments = (count.comments as f64) / (total as f64) * 100.0;
        let percent_empty = (count.empty as f64) / (total as f64) * 100.0;

        println!(
            "{:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10} | {:<10.1} | {:<10.1} | {:<10.1}",
            extension.to_str().unwrap(),
            count_tuple.1,
            count.total(),
            count.code,
            count.comments,
            count.empty,
            percent_code,
            percent_comments,
            percent_empty
        );
    }
}

fn count_in_files(
    files: &[(PathBuf, OsString)],
    langs: HashMap<&str, Language>,
    count_lines: fn(&str, &Language) -> Counts,
) -> HashMap<OsString, (Counts, usize)> {
    let mut counts_by_extension: HashMap<OsString, (Counts, usize)> = HashMap::new();

    for (path, extension) in files {
        let contents = match fs::read_to_string(path) {
            Ok(res) => res,
            Err(_) => {
                // eprintln!("Error reading file {path:?}: {e:?}");
                continue;
            }
        };

        let Some(extension_str) = extension.to_str() else {
            continue;
        };

        let Some(lang) = langs.get(&extension_str) else {
            continue;
        };

        let count = count_lines(&contents, lang);
        // counts.push((count, extension));

        counts_by_extension
            // TODO: why do I need into() here?
            .entry(extension.into())
            .and_modify(|c| *c = (c.0.add(&count), c.1 + 1))
            .or_insert((count, 1));
    }

    counts_by_extension
}

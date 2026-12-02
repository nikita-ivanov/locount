use std::{ffi::OsString, path::PathBuf};

use crate::language::languages;

const HELP_STRING: &str = "Usage: locount [--mode | -m] [--extension] [--exclude] [path] ";
const EXCLUDE_DIRS: &[&str] = &["target", "node_modules"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CountMode {
    Fast,
    Exact,
}

#[derive(Debug)]
pub struct Args {
    pub path: PathBuf,
    pub count_mode: CountMode,
    pub extensions: Vec<OsString>,
    pub exclude_dirs: Vec<String>,
}

#[derive(PartialEq, Eq)]
enum State {
    Start,
    ExpectingMode,
    ExpectingExtension,
    ExpectingExcludeDirs,
}

#[derive(Debug, PartialEq)]
pub enum ArgsError {
    InvalidArgument,
}

pub fn parse_args(args: impl Iterator<Item = String>) -> Result<Args, ArgsError> {
    let mut state = State::Start;

    let mut path: Option<PathBuf> = None;
    let mut mode: Option<CountMode> = None;
    let mut extensions: Vec<String> = Vec::new();
    let mut exclude_dirs: Vec<String> = Vec::new();

    for arg in args {
        match state {
            State::Start => match arg.as_str() {
                "--help" => {
                    println!("{}", HELP_STRING);
                    std::process::exit(0);
                }
                "--mode" | "-m" => {
                    state = State::ExpectingMode;
                }
                "--extension" => {
                    state = State::ExpectingExtension;
                }
                "--exclude" => {
                    state = State::ExpectingExcludeDirs;
                }
                _ => {
                    if arg.starts_with("-") {
                        eprintln!("Invalid positional argument: {arg}");
                        eprintln!("{}", HELP_STRING);
                        return Err(ArgsError::InvalidArgument);
                    }

                    path = Some(PathBuf::from(&arg));
                }
            },
            State::ExpectingMode => {
                match arg.as_str() {
                    "fast" => {
                        mode = Some(CountMode::Fast);
                    }
                    "exact" => {
                        mode = Some(CountMode::Exact);
                    }
                    _ => {
                        eprintln!("Unknown --mode argument: {arg}. Supported values: fast, exact.");
                        return Err(ArgsError::InvalidArgument);
                    }
                }
                state = State::Start;
            }
            State::ExpectingExtension => {
                if arg.starts_with("-") {
                    eprintln!("Invalid value parameter value {arg}");
                }
                extensions = arg.split(",").map(|s| s.to_string()).collect();
                state = State::Start;
            }
            State::ExpectingExcludeDirs => {
                if arg.starts_with("-") {
                    eprintln!("Invalid value parameter value {arg}");
                }

                exclude_dirs = arg.split(",").map(|s| s.to_string()).collect();
                state = State::Start;
            }
        }
    }

    if state != State::Start {
        eprintln!("Missing value for last flag.");
        eprintln!("{}", HELP_STRING);
        return Err(ArgsError::InvalidArgument);
    }

    exclude_dirs.extend(EXCLUDE_DIRS.iter().map(|s| s.to_string()));

    if extensions.is_empty() {
        extensions = languages().iter().map(|p| p.0.to_string()).collect();
    }

    Ok(Args {
        path: path.unwrap_or_else(|| std::env::current_dir().unwrap()),
        count_mode: mode.unwrap_or(CountMode::Fast),
        extensions: extensions.iter().map(OsString::from).collect(),
        exclude_dirs,
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use crate::{
        args::{ArgsError, CountMode, EXCLUDE_DIRS, parse_args},
        language::languages,
    };

    #[test]
    fn test_parser() {
        let cli_args = ["--extension", "rs", "--mode", "exact"];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();

        assert_eq!(parsed_args.extensions, vec![OsString::from("rs")]);
        assert_eq!(parsed_args.count_mode, CountMode::Exact);
        assert_eq!(parsed_args.exclude_dirs, EXCLUDE_DIRS);
    }

    #[test]
    fn test_parser_panics_on_invalid_input() {
        let cli_args = ["--extension", "rs", "--mode", "invalid"];
        let result = parse_args(cli_args.iter().map(|s| s.to_string()));
        assert_eq!(result.err().unwrap(), ArgsError::InvalidArgument);
    }

    #[test]
    fn test_no_args_resolves_to_defaults() {
        let cli_args: &[String] = &[];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();

        assert_eq!(parsed_args.count_mode, CountMode::Fast);
        assert_eq!(parsed_args.exclude_dirs, EXCLUDE_DIRS);

        let mut parsed_extensions = parsed_args.extensions;
        parsed_extensions.sort();

        let mut expected_extensions = languages()
            .iter()
            .map(|p| OsString::from(p.0))
            .collect::<Vec<OsString>>();
        expected_extensions.sort();

        assert_eq!(parsed_extensions, expected_extensions);
    }

    #[test]
    fn test_multiple_excludes_supported() {
        let cli_args = ["--exclude", "dir1,file1.rs"];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();

        let mut expected_exclude = vec!["dir1", "file1.rs"];
        expected_exclude.extend(EXCLUDE_DIRS);
        assert_eq!(parsed_args.exclude_dirs, expected_exclude);

        // test single dir also works
        let cli_args = ["--exclude", "dir1"];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();

        let mut expected_exclude = vec!["dir1"];
        expected_exclude.extend(EXCLUDE_DIRS);
        assert_eq!(parsed_args.exclude_dirs, expected_exclude);
    }

    #[test]
    fn test_multiple_extensions_supported() {
        let cli_args = ["--extension", "rs,py"];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();
        assert_eq!(parsed_args.extensions, ["rs", "py"]);

        let cli_args = ["--extension", "rs"];
        let parsed_args = parse_args(cli_args.iter().map(|s| s.to_string())).unwrap();
        assert_eq!(parsed_args.extensions, ["rs"]);
    }
}

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

fn path_to_file_name(path: &Path) -> Option<&str> {
    let file_name = path.file_name()?;
    let file_name_str = file_name.to_str()?;
    Some(file_name_str)
}

pub fn list_files(
    path: &Path,
    extensions: &[OsString],
    exclude_dirs: &[String],
) -> Vec<(PathBuf, OsString)> {
    if path.is_file() {
        let Some(ext) = path.extension() else {
            return Vec::new();
        };

        return vec![(path.to_path_buf(), ext.to_owned())];
    }

    let mut directories = Vec::from([path.to_path_buf()]);
    let mut files: Vec<(PathBuf, OsString)> = Vec::new();

    while !&directories.is_empty() {
        let current_dir = directories.pop().unwrap();

        let current_dir = match fs::read_dir(&current_dir) {
            Ok(d) => d,
            Err(_) => {
                continue;
            }
        };

        for item in current_dir {
            let Ok(item) = item else {
                continue;
            };

            let path = item.path();

            let Ok(file_type) = item.file_type() else {
                continue;
            };

            if file_type.is_file() {
                let Some(file_name) = path_to_file_name(&path) else {
                    continue;
                };

                if file_name.starts_with(".") {
                    continue;
                }

                if exclude_dirs.contains(&file_name.to_string()) {
                    continue;
                }

                let Some(ext) = path.extension() else {
                    continue;
                };

                if extensions.contains(&ext.to_os_string()) {
                    files.push((path.clone(), ext.to_owned()));
                }
            } else if file_type.is_dir() {
                let Some(dir_name) = path_to_file_name(&path) else {
                    continue;
                };

                if dir_name.starts_with(".") || exclude_dirs.iter().any(|d| d == dir_name) {
                    continue;
                }

                directories.push(path);
            } else {
                continue;
            }
        }
    }

    files
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use crate::discovery::list_files;

    fn random_string() -> String {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();

        let number = seconds % 33333;

        number.to_string()
    }

    #[test]
    fn test_list_files() {
        let temp_dir = std::env::temp_dir();

        let dir_root = temp_dir.join("locount_test_".to_string() + &random_string());
        std::fs::create_dir(dir_root.clone()).unwrap();

        let dir_1 = dir_root.join("src");
        std::fs::create_dir(dir_1.clone()).unwrap();

        let dir_target = dir_root.join("target");
        std::fs::create_dir(dir_target.clone()).unwrap();

        let file1_path = dir_1.clone().join("main.rs");
        std::fs::File::create(file1_path.clone()).unwrap();

        let file2_path = dir_1.clone().join("lib.rs");
        std::fs::File::create(file2_path.clone()).unwrap();

        let _ = dir_root.clone().join(".env");
        std::fs::File::create(file2_path.clone()).unwrap();

        let file4_path = dir_target.clone().join("should_not_count.rs");
        std::fs::File::create(file4_path.clone()).unwrap();

        let mut files = list_files(&dir_root, &[OsString::from("rs")], &["target".to_string()]);
        files.sort();

        // dir_root/
        //   .env
        //   target/
        //      should_not_count.rs
        //   src/
        //      main.rs
        //      lib.rs
        //
        let mut expected_files = vec![
            (file1_path, OsString::from("rs")),
            (file2_path, OsString::from("rs")),
        ];
        expected_files.sort();

        assert_eq!(files, expected_files);
    }
}

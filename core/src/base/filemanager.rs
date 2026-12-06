use std::{error::Error, fmt::Display, path::PathBuf};

use lazy_static::lazy_static;
use spin::{RwLock, RwLockReadGuard};

lazy_static! {
    static ref PATHS: RwLock<Vec<PathBuf>> = RwLock::new({
        let mut paths = Vec::new();
        paths.push(std::env::current_dir().unwrap());
        paths.push(std::env::current_exe().unwrap());
        paths
    });
}

pub struct FileManager;

#[derive(Debug)]
pub enum FileManagerError {
    FilenameNotInPath(PathBuf),
}

impl Display for FileManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for FileManagerError {}

impl FileManager {
    pub fn add_path<P: Into<PathBuf>>(path: P) {
        let path = path.into();
        assert!(
            path.is_absolute() && path.is_dir(),
            "Only an absolute path to a directory can be added as path"
        );
        let mut paths = PATHS.write();
        paths.retain(|p| p != &path);
        paths.insert(0, path);
    }

    pub fn exists<P: Into<PathBuf>>(filename: P) -> bool {
        let filename = filename.into();
        if filename.is_relative() {
            for mut path in PATHS.read().iter().cloned() {
                path.push(&filename);
                if path.exists() && path.is_file() {
                    return true;
                }
            }
            false
        } else {
            filename.exists() && filename.is_file()
        }
    }

    pub fn resolve<P: Into<PathBuf>>(filename: P) -> Result<PathBuf, FileManagerError> {
        let filename = filename.into();
        if filename.is_relative() {
            for mut path in PATHS.read().iter().cloned() {
                path.push(&filename);
                if path.exists() {
                    return Ok(path);
                }
            }
            Err(FileManagerError::FilenameNotInPath(filename))
        } else {
            Ok(filename)
        }
    }

    pub fn paths() -> RwLockReadGuard<'static, Vec<PathBuf>> {
        PATHS.read()
    }
}

#[test]
fn add_path_and_check_if_file_exists() {
    FileManager::add_path(std::env::current_dir().unwrap());
    FileManager::add_path(std::env::current_exe().unwrap().parent().unwrap());

    assert!(FileManager::exists("./src/base/filemanager.rs"));
}

use std::{
    collections::HashSet,
    error::Error,
    fmt::Display,
    path::{Path, PathBuf},
};

use lazy_static::lazy_static;
use spin::{RwLock, RwLockReadGuard};

lazy_static! {
    static ref PATHS: RwLock<HashSet<PathBuf>> = RwLock::new({
        let mut paths = HashSet::new();
        paths.insert(std::env::current_dir().unwrap());
        paths.insert(std::env::current_exe().unwrap());
        paths
    });
}

pub struct PathManager;

#[derive(Debug)]
pub enum PathManagerError {
    FilenameNotInPath,
}

impl Display for PathManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for PathManagerError {}

impl PathManager {
    pub fn add_path(path: PathBuf) {
        assert!(
            path.is_absolute() && path.is_dir(),
            "Only an absolute path to a directory can be added as path"
        );
        PATHS.write().insert(path);
    }

    pub fn exists(filename: &Path) -> bool {
        if filename.is_relative() {
            for mut path in PATHS.read().iter().cloned() {
                path.push(filename);
                if path.exists() {
                    return true;
                }
            }
            false
        } else {
            filename.exists()
        }
    }

    pub fn resolve(filename: PathBuf) -> Result<PathBuf, PathManagerError> {
        if filename.is_relative() {
            for mut path in PATHS.read().iter().cloned() {
                path.push(&filename);
                if path.exists() {
                    return Ok(path);
                }
            }
            Err(PathManagerError::FilenameNotInPath)
        } else {
            Ok(filename)
        }
    }

    pub fn paths() -> RwLockReadGuard<'static, HashSet<PathBuf>> {
        PATHS.read()
    }
}

#[test]
fn add_path_and_check_if_file_exists() {
    PathManager::add_path(std::env::current_dir().unwrap());
    PathManager::add_path(std::env::current_exe().unwrap());

    assert!(PathManager::exists(&PathBuf::from(
        "./src/base/pathmanager.rs"
    )));
}

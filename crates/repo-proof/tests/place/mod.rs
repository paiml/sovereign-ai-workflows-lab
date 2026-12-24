//! A repo in a new folder, and a folder `bin` with the tools of the test: small scripts that print what the test says.

use repo_proof::ask::Repo;
use std::fs::{create_dir_all, set_permissions, write, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

pub struct Place(TempDir);

impl Place {
    pub fn new() -> Place {
        let place = Place(tempfile::tempdir().unwrap());
        place.git(&["init", "-q"]);
        place
    }

    fn path(&self, name: &str) -> PathBuf {
        let path = self.0.path().join(name);
        create_dir_all(path.parent().unwrap()).unwrap();
        path
    }

    fn git(&self, words: &[&str]) {
        let mut git = Command::new("git");
        git.args(words).current_dir(&self.0).env_remove("GIT_DIR");
        assert!(git.status().unwrap().success());
    }

    /// Write a file and tell git about it.
    pub fn file(&self, name: &str, text: &str) -> &Place {
        write(self.path(name), text).unwrap();
        self.git(&["add", "-f", name]);
        self
    }

    /// The tool `name` runs `script`.
    pub fn tool(&self, name: &str, script: &str) -> &Place {
        let path = self.path(&format!("bin/{name}"));
        write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        set_permissions(path, Permissions::from_mode(0o755)).unwrap();
        self
    }

    pub fn look<T>(&self, check: impl Fn(&Repo) -> T) -> T {
        let path = format!("{}:/usr/bin:/bin", self.path("bin").display());
        let dir = self.0.path();
        check(&Repo { dir, path: &path })
    }
}

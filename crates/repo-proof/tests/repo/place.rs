//! A repo in a new folder, and a folder `bin` with the tools of the test: small scripts that print what the test says.

use repo_proof::ask::Repo;
use std::process::Command;
use tempfile::TempDir;

pub struct Place(TempDir);

impl Place {
    pub fn new() -> Place {
        let place = Place(tempfile::tempdir().unwrap());
        place.run("mkdir bin && git init -q", &[]);
        place
    }

    /// Another program writes the files: one that this program writes can be busy when it is started.
    /// It sees nothing of the machine's settings, so git does not sign here and starts no hooks.
    fn run(&self, script: &str, words: &[&str]) -> &Place {
        let mut shell = Command::new("sh");
        shell.env_clear().env("PATH", "/usr/bin:/bin");
        shell.env("GIT_CONFIG_NOSYSTEM", "1");
        shell.args(["-ec", script, "sh"]).args(words);
        assert!(shell.current_dir(&self.0).status().unwrap().success());
        self
    }

    /// Write a file and tell git about it.
    pub fn file(&self, name: &str, text: &str) -> &Place {
        let script = r#"mkdir -p "$(dirname "$1")"; printf %s "$2" > "$1"; git add -f "$1""#;
        self.run(script, &[name, text])
    }

    /// Write a file that git does not know, later than all others.
    pub fn late(&self, name: &str, text: &str) -> &Place {
        let script = r#"sleep 0.02; mkdir -p "$(dirname "$1")"; printf %s "$2" > "$1""#;
        self.run(script, &[name, text])
    }

    /// Put all files that git knows into a commit.
    pub fn commit(&self) -> &Place {
        let who = "git -c user.name=a -c user.email=a@example.com";
        self.run(&format!("{who} commit -q -m a"), &[])
    }

    /// The tool `name` runs `script`.
    pub fn tool(&self, name: &str, script: &str) -> &Place {
        let write = r#"printf '#!/bin/sh\n%s\n' "$2" > "bin/$1"; chmod +x "bin/$1""#;
        self.run(write, &[name, script])
    }

    pub fn look<T>(&self, check: impl Fn(&Repo) -> T) -> T {
        let dir = self.0.path();
        let path = format!("{}/bin:/usr/bin:/bin", dir.display());
        check(&Repo { dir, path: &path })
    }
}

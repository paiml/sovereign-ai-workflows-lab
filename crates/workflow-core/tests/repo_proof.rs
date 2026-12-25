//! The gate of this repo runs the tests of `workflow-core`. This file adds the tests of `repo-proof` to them.
//! Some of them share the module `place`, because each also runs alone in its own crate.
#![allow(clippy::duplicate_mod)]

#[path = "../../repo-proof/tests/ask.rs"]
mod ask;
#[path = "../../repo-proof/tests/contracts.rs"]
mod contracts;
#[path = "../../repo-proof/tests/demos.rs"]
mod demos;
#[path = "../../repo-proof/tests/form.rs"]
mod form;
#[path = "../../repo-proof/tests/found.rs"]
mod found;
#[path = "../../repo-proof/tests/shell.rs"]
mod shell;
#[path = "../../repo-proof/tests/shown.rs"]
mod shown;

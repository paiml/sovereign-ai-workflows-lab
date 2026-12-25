//! The gate of this repo runs the tests of `workflow-core`. This file adds the tests of `repo-proof` to them.

#[path = "../../repo-proof/tests/demos.rs"]
mod demos;
#[path = "../../repo-proof/tests/form.rs"]
mod form;
#[path = "../../repo-proof/tests/found.rs"]
mod found;
#[path = "../../repo-proof/tests/html.rs"]
mod html;
#[path = "../../repo-proof/tests/page.rs"]
mod page;
#[path = "../../repo-proof/tests/parts.rs"]
mod parts;
#[path = "../../repo-proof/tests/repo/main.rs"]
mod repo;
#[path = "../../repo-proof/tests/shell.rs"]
mod shell;
#[path = "../../repo-proof/tests/shown.rs"]
mod shown;

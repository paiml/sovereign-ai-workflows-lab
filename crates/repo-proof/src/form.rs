//! The form of a demo file: a title, the place where it runs, and steps. A step is a quote (what the lesson says, with
//! at least one claim as `code`) and a `console` block (the commands, and what they printed). Nothing else is allowed.

/// What the lesson says, and the commands that show it.
#[derive(Debug, Clone, PartialEq)]
pub struct Step<'a> {
    pub says: &'a str,
    pub commands: Vec<String>,
}

/// A demo file. `at` is a tag or `HEAD`.
#[derive(Debug, Clone, PartialEq)]
pub struct Form<'a> {
    pub title: &'a str,
    pub at: &'a str,
    pub steps: Vec<Step<'a>>,
}

/// Read a demo file. Err says what does not keep the form.
pub fn form(text: &str) -> Result<Form<'_>, String> {
    let mut parts = text.strip_suffix('\n').unwrap_or("").split("\n\n> ");
    let head = parts.next().unwrap_or("");
    let steps = parts.map(step).collect::<Result<Vec<_>, _>>()?;
    let title = head.strip_prefix("# ").and_then(|t| t.lines().next());
    let title = title.unwrap_or("").trim();
    let tag = head.split_once("\n\nRuns at tag `");
    let tag = tag.and_then(|(_, rest)| rest.split_once('`'));
    let at = tag.map_or("HEAD", |(tag, _)| tag);
    let no_tag = at.is_empty() || at.contains(char::is_whitespace);
    if title.is_empty() || no_tag || head != intro(title, at) || steps.is_empty() {
        return Err(
            "this is not a title, a place and steps, with one line end after the last".into(),
        );
    }
    Ok(Form { title, at, steps })
}

/// The lines above the steps. A demo runs at the tag of a lesson, or at the commit of the file.
pub fn intro(title: &str, at: &str) -> String {
    let (place, get) = match at {
        "HEAD" => ("this commit".into(), "make a fresh clone".into()),
        tag => (
            format!("tag `{tag}`"),
            format!("`git checkout {tag}` in a fresh clone"),
        ),
    };
    format!(
        "# {title}\n\nRuns at {place}. To type it yourself: {get}, then the lines after each `$`."
    )
}

/// Does this line belong to the form of the file? Then no output may look like it.
pub fn is_mark(line: &str) -> bool {
    let mut marks = ["```", "~~~", ">", "$ "].iter();
    marks.any(|m| line.trim_start().starts_with(m))
}

/// The claims in what the lesson says: the words written as `code`.
pub fn claims(says: &str) -> impl Iterator<Item = &str> {
    says.split('`').skip(1).step_by(2)
}

/// One step: a quote of one line with a claim, and a block that starts with a command. A command is one line, and
/// not a comment alone.
fn step(part: &str) -> Result<Step<'_>, String> {
    let (says, rest) = part.split_once("\n\n```console\n").unwrap_or_default();
    let block = rest.strip_suffix("\n```").unwrap_or_default();
    let plain = |l: &str| l.starts_with("$ ") || !is_mark(l);
    let named = claims(says).count() > 0 && claims(says).all(|c| !c.trim().is_empty());
    let claimed = named && says.matches('`').count() % 2 == 0 && !says.contains('\n');
    let commands = block.lines().filter_map(|l| l.strip_prefix("$ "));
    let commands: Vec<String> = commands.map(String::from).collect();
    let runs_nothing = |c: &String| c.trim().is_empty() || c.trim().starts_with('#');
    let empty = commands.iter().any(runs_nothing);
    if !claimed || empty || !block.starts_with("$ ") || !block.lines().all(plain) {
        return Err(format!("this is not one quote and one block: {part}"));
    }
    Ok(Step { says, commands })
}

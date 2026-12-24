//! What a command printed, as the lesson sees it: the times are hidden, and a claim must stand there as whole words.

/// `2026-01-31T12:00:00Z` becomes `<time>`: a time is the only thing that may differ from run to run.
pub fn hide_times(text: &str) -> String {
    let fits = |(c, p): (u8, &u8)| c == *p || (*p == b'0' && c.is_ascii_digit());
    let is_time = |t: &str| t.bytes().zip(b"0000-00-00T00:00:00Z").all(fits);
    let (mut hidden, mut rest) = (String::new(), text);
    while let Some(c) = rest.chars().next() {
        let time = rest.get(..20).is_some_and(is_time);
        match time {
            true => hidden += "<time>",
            false => hidden.push(c),
        }
        rest = &rest[if time { 20 } else { c.len_utf8() }..];
    }
    hidden
}

/// Does one line of `printed` hold `claim` as whole words? `commits=1` is not in `commits=12`. A time shows nothing.
///
/// A point or a comma before a digit belongs to the number, so `1` is not in `1.5`, `.1`, `1,000` or `1,2`.
pub fn shows(printed: &str, claim: &str) -> bool {
    let whole = |line: &str, i: usize| {
        let Some(after) = line[i..].strip_prefix(claim) else {
            return false;
        };
        let (before, mut after) = (line[..i].chars().next_back(), after.chars());
        !goes_on(before, claim.chars().next()) && !goes_on(after.next(), after.next())
    };
    let text = hide_times(printed).replace("<time>", "\n");
    let mut lines = text.lines();
    lines.any(|l| l.char_indices().any(|(i, _)| whole(l, i)))
}

/// Does the character beside a claim belong to its first or last word? `right` is the one to the right of `beside`.
fn goes_on(beside: Option<char>, right: Option<char>) -> bool {
    match beside {
        Some('.' | ',') => right.is_some_and(|c| c.is_ascii_digit()),
        beside => beside.is_some_and(|c| c.is_alphanumeric() || "_-".contains(c)),
    }
}

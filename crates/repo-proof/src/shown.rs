//! What a command printed, as the lesson sees it: the times are hidden, and a claim must stand there as whole words.

/// `2026-01-31T12:00:00Z` becomes `<time>`: a time is the only thing that may differ from run to run.
pub fn hide_times(text: &str) -> String {
    put_for_times("<time>", text)
}

fn put_for_times(mark: &str, text: &str) -> String {
    let fits = |(c, p): (u8, &u8)| c == *p || (*p == b'0' && c.is_ascii_digit());
    let is_time = |t: &str| t.bytes().zip(b"0000-00-00T00:00:00Z").all(fits);
    let (mut hidden, mut rest) = (String::new(), text);
    while let Some(c) = rest.chars().next() {
        let time = rest.get(..20).is_some_and(is_time);
        match time {
            true => hidden += mark,
            false => hidden.push(c),
        }
        rest = &rest[if time { 20 } else { c.len_utf8() }..];
    }
    hidden
}

/// Does one line of `printed` hold `claim` as whole words? `commits=1` is not in `commits=12`. A time shows nothing.
/// `printed` is the output as it came, before `hide_times`. A colour code in it is text like all other text.
///
/// The claim is not there when the text goes on beside it. It goes on with a letter, a digit, `_` or `-`; with a point or
/// a comma before a digit (`1` is not in `1.5` or `1,2`); with an apostrophe between two letters or digits (`can` is not
/// in `can't`). It does not go on with any other sign, and not with a time: a time is hidden, so `x` stands alone in
/// `x2026-01-31T12:00:00Z`. A sign at the end of a claim follows the same rule: `.rs` is not in `a.rs`. An empty claim
/// has no meaning here; the form of a demo refuses it.
pub fn shows(printed: &str, claim: &str) -> bool {
    let (first, last) = (claim.chars().next(), claim.chars().next_back());
    let whole = |line: &str, i: usize| {
        let Some(after) = line[i..].strip_prefix(claim) else {
            return false;
        };
        let (mut before, mut after) = (line[..i].chars().rev(), after.chars());
        let (beside, left) = (before.next(), before.next());
        !goes_on(left, beside, first) && !goes_on(last, after.next(), after.next())
    };
    let text = put_for_times("\n", printed);
    let mut lines = text.lines();
    lines.any(|l| l.char_indices().any(|(i, _)| whole(l, i)))
}

/// Does the sign `beside` a claim belong to its first or last word? `left` and `right` are the signs around it.
fn goes_on(left: Option<char>, beside: Option<char>, right: Option<char>) -> bool {
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    match beside {
        Some('.' | ',') => right.is_some_and(|c| c.is_ascii_digit()),
        Some('\'' | '’') => letter(left) && letter(right),
        beside => letter(beside) || beside.is_some_and(|c| "_-".contains(c)),
    }
}

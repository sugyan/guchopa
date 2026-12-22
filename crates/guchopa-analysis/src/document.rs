//! The generated part of a document: the text between two marker comments.

/// The line of a document behind which the generated part starts.
pub const BEGIN: &str = "<!-- guchopa-analysis report: begin -->";

/// The line of a document in front of which the generated part ends.
pub const END: &str = "<!-- guchopa-analysis report: end -->";

/// Returns `document` with `part` between its two marker lines in place of
/// what was there. Everything outside of the markers and the markers
/// themselves stay as they are.
///
/// # Errors
///
/// Returns a message when the document does not have each of the two lines
/// exactly once and in this order.
pub fn with_part(document: &str, part: &str) -> Result<String, String> {
    let begin = only_line(document, BEGIN)?;
    let end = only_line(document, END)?;
    if end < begin {
        return Err(format!("the line `{END}` stands in front of `{BEGIN}`"));
    }
    let head = &document[..begin + BEGIN.len()];
    let tail = &document[end..];
    Ok(format!("{head}\n\n{}\n\n{tail}", part.trim_matches('\n')))
}

/// Where the only line of `document` that is `marker` starts.
fn only_line(document: &str, marker: &str) -> Result<usize, String> {
    let mut starts = Vec::new();
    let mut start = 0;
    for line in document.split_inclusive('\n') {
        if line.trim_end() == marker {
            starts.push(start);
        }
        start += line.len();
    }
    match starts[..] {
        [start] => Ok(start),
        [] => Err(format!("there is no line `{marker}`")),
        _ => Err(format!("the line `{marker}` is there more than once")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_replaces_what_stands_between_the_markers() {
        let document = format!("# Title\n\n{BEGIN}\nold\n\nlines\n{END}\n\nThe rest.\n");
        let expected = format!("# Title\n\n{BEGIN}\n\nnew\n\n{END}\n\nThe rest.\n");
        let once = with_part(&document, "new\n");
        assert_eq!(once.as_ref(), Ok(&expected));
        // The same part changes nothing any more.
        assert_eq!(with_part(&expected, "new\n"), Ok(expected));
    }

    #[test]
    fn the_first_part_goes_between_two_empty_markers() {
        let document = format!("{BEGIN}\n{END}");
        let expected = format!("{BEGIN}\n\na\nb\n\n{END}");
        assert_eq!(with_part(&document, "a\nb\n"), Ok(expected));
    }

    #[test]
    fn a_document_without_its_two_markers_is_refused() {
        for (document, message) in [
            (format!("text\n{END}\n"), "there is no line"),
            (format!("{BEGIN}\ntext\n"), "there is no line"),
            // A marker in the middle of a line is none.
            (format!("see {BEGIN}\n{END}\n"), "there is no line"),
            (format!("{BEGIN}\n{BEGIN}\n{END}\n"), "more than once"),
            (format!("{END}\n{BEGIN}\n"), "in front of"),
        ] {
            let error = with_part(&document, "new").expect_err("the markers are wrong");
            assert!(error.contains(message), "{error}");
        }
    }
}

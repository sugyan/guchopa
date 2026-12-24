//! The generated parts of a document: for each game the text between two
//! marker comments.

use guchopa_core::Hands;

/// The lines of a document between which the generated part of a game
/// stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Markers {
    /// The line behind which the part starts.
    pub begin: &'static str,
    /// The line in front of which it ends.
    pub end: &'static str,
}

/// The markers of a game. Those of the two-hand game do not name it.
pub const fn markers(hands: Hands) -> Markers {
    match hands {
        Hands::Two => Markers {
            begin: "<!-- guchopa-analysis report: begin -->",
            end: "<!-- guchopa-analysis report: end -->",
        },
        Hands::Three => Markers {
            begin: "<!-- guchopa-analysis report --hands 3: begin -->",
            end: "<!-- guchopa-analysis report --hands 3: end -->",
        },
    }
}

/// Returns `document` with `part` between its two marker lines in place of
/// what was there. Everything outside of the markers and the markers
/// themselves stay as they are, and with them the part of the other game.
///
/// # Errors
///
/// Returns a message when the document does not have each of the two lines
/// exactly once and in this order.
pub fn with_part(document: &str, markers: Markers, part: &str) -> Result<String, String> {
    let Markers { begin, end } = markers;
    let from = only_line(document, begin)?;
    let to = only_line(document, end)?;
    if to < from {
        return Err(format!("the line `{end}` stands in front of `{begin}`"));
    }
    let head = &document[..from + begin.len()];
    let tail = &document[to..];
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

    const TWO: Markers = markers(Hands::Two);
    const THREE: Markers = markers(Hands::Three);

    #[test]
    fn the_part_replaces_what_stands_between_the_markers() {
        for markers in [TWO, THREE] {
            let Markers { begin, end } = markers;
            let document = format!("# Title\n\n{begin}\nold\n\nlines\n{end}\n\nThe rest.\n");
            let expected = format!("# Title\n\n{begin}\n\nnew\n\n{end}\n\nThe rest.\n");
            let once = with_part(&document, markers, "new\n");
            assert_eq!(once.as_ref(), Ok(&expected));
            // The same part changes nothing any more.
            assert_eq!(with_part(&expected, markers, "new\n"), Ok(expected));
        }
    }

    #[test]
    fn the_first_part_goes_between_two_empty_markers() {
        let Markers { begin, end } = TWO;
        let document = format!("{begin}\n{end}");
        let expected = format!("{begin}\n\na\nb\n\n{end}");
        assert_eq!(with_part(&document, TWO, "a\nb\n"), Ok(expected));
    }

    #[test]
    fn the_part_of_the_other_game_is_left_alone() {
        let part =
            |Markers { begin, end }: Markers, text: &str| format!("{begin}\n\n{text}\n\n{end}\n");
        let document = |two: &str, three: &str| {
            format!("Text.\n{}Text.\n{}", part(TWO, two), part(THREE, three))
        };
        let old = document("two", "three");
        assert_eq!(with_part(&old, TWO, "new"), Ok(document("new", "three")));
        assert_eq!(with_part(&old, THREE, "new"), Ok(document("two", "new")));
        // A document with the part of one game has no place for the other.
        let error = with_part(&part(TWO, "two"), THREE, "new").expect_err("there is no place");
        assert!(error.contains(THREE.begin), "{error}");
    }

    #[test]
    fn a_document_without_its_two_markers_is_refused() {
        let Markers { begin, end } = TWO;
        for (document, message) in [
            (format!("text\n{end}\n"), "there is no line"),
            (format!("{begin}\ntext\n"), "there is no line"),
            // A marker in the middle of a line is none.
            (format!("see {begin}\n{end}\n"), "there is no line"),
            (format!("{begin}\n{begin}\n{end}\n"), "more than once"),
            (format!("{end}\n{begin}\n"), "in front of"),
        ] {
            let error = with_part(&document, TWO, "new").expect_err("the markers are wrong");
            assert!(error.contains(message), "{error}");
        }
    }
}

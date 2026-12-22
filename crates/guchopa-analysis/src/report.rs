//! The report: the measurements behind the difficulty tiers as tables in
//! Markdown.

use guchopa_generator::{GENERATOR_VERSION, GeneratorParams};
use guchopa_solver::logic::Difficulty;

use crate::markdown::{Table, board, wrapped};
use crate::samples::Samples;
use crate::scope::Scope;

mod comfort;
mod ladder;
mod minimal;
mod techniques;
pub mod texture;
mod times;
mod what_if;
mod yields;

/// A part of the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The techniques with their tiers, and the limits of the solver.
    Ladder,
    /// The ratings of puzzles that are minimal for the uniqueness alone.
    Minimal,
    /// The same ratings under other limits of the solver.
    Limits,
    /// How often an attempt reaches each difficulty, and the capability
    /// table.
    Yield,
    /// How often each technique makes a step.
    Techniques,
    /// How long the chains of the what-if steps are, and how many of them
    /// a puzzle has.
    WhatIf,
    /// What the comfort condition does.
    Comfort,
    /// Clues, steps and places to look.
    Texture,
    /// The times, which depend on the machine.
    Times,
}

impl Part {
    /// Every part in the order of the report.
    pub const ALL: [Part; 9] = [
        Part::Ladder,
        Part::Minimal,
        Part::Limits,
        Part::Yield,
        Part::Techniques,
        Part::WhatIf,
        Part::Comfort,
        Part::Texture,
        Part::Times,
    ];

    /// The name of the part on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            Part::Ladder => "ladder",
            Part::Minimal => "minimal",
            Part::Limits => "limits",
            Part::Yield => "yield",
            Part::Techniques => "techniques",
            Part::WhatIf => "what-if",
            Part::Comfort => "comfort",
            Part::Texture => "texture",
            Part::Times => "times",
        }
    }

    /// The part with the given name.
    pub fn from_name(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }

    /// Whether the part shows times. All other parts are the same on every
    /// machine.
    pub fn is_timed(self) -> bool {
        self == Part::Times
    }

    /// Makes the part.
    fn write(self, samples: &Samples<'_>) -> String {
        match self {
            Part::Ladder => ladder::part(),
            Part::Minimal => minimal::ratings(samples),
            Part::Limits => minimal::other_limits(samples),
            Part::Yield => yields::part(samples),
            Part::Techniques => techniques::part(samples),
            Part::WhatIf => what_if::part(samples),
            Part::Comfort => comfort::part(samples),
            Part::Texture => texture::part(samples),
            Part::Times => times::part(samples),
        }
    }
}

/// Makes the report on `scope` with `parts`, in the order of
/// [`Part::ALL`]. `arguments` are those of the command that asks for it;
/// the report starts with the command, so that it can be made again.
///
/// Without [`Part::Times`] the text depends on nothing but the arguments
/// and the code: neither the machine nor the number of threads shows.
pub fn report(scope: &Scope, parts: &[Part], arguments: &str) -> String {
    let samples = Samples::new(scope);
    let mut parts = parts.to_vec();
    parts.sort_unstable();
    parts.dedup();

    let timed = parts.iter().any(|part| part.is_timed());
    let mut text = wrapped(&format!(
        "The tables below are generated, with version {GENERATOR_VERSION} of the generator. This \
         command prints them again, and with `--write` and the path of a document it puts them \
         between the two markers there:"
    ));
    text += &format!(
        "\n```bash\ncargo run --release -p guchopa-analysis -- report{arguments}\n```\n\n"
    );
    text += &wrapped(if timed {
        "The section on times depends on the machine. Everything else is the same wherever the \
         command runs, whatever the number of its threads."
    } else {
        "They are the same wherever the command runs, whatever the number of its threads."
    });
    for part in parts {
        text.push('\n');
        text += &part.write(&samples);
    }
    text
}

/// The columns that name a request, for the row of a table.
fn request_cells(request: &GeneratorParams) -> Vec<String> {
    vec![
        board(request.size),
        request.style.to_string(),
        String::from(request.difficulty.map_or("any", Difficulty::name)),
    ]
}

/// The sentence that says where the seeds of a sample start.
fn first_seed(scope: &Scope) -> String {
    format!("The seeds start at {}.", scope.first_seed)
}

/// What stands in place of a table on puzzles that the generator does not
/// make.
const NOT_OFFERED: &str = "The generator offers none of the sizes and the styles.\n";

/// A table, or [`NOT_OFFERED`] when it has no row.
fn shown(table: &Table) -> String {
    if table.is_empty() {
        String::from(NOT_OFFERED)
    } else {
        table.to_string()
    }
}

/// `yes` or `no`, for a table.
fn yes_or_no(answer: bool) -> String {
    String::from(if answer { "yes" } else { "no" })
}

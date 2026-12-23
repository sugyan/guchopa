#![doc = include_str!("../README.md")]

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;

use clap::{Args, Parser, Subcommand};
use guchopa_core::{Hands, ParseError, Puzzle, Rules};
use guchopa_generator::{Style, sampled_sizes};
use guchopa_solver::{ExactSolver, Uniqueness};

use report::Part;
use scope::{Amounts, PerSize, Scope};

mod case;
mod document;
mod making;
mod markdown;
mod orders;
mod parallel;
mod profile;
mod report;
mod rule;
mod samples;
mod scope;

/// Measures the difficulty tiers of guchopa logic puzzles.
#[derive(Debug, Parser)]
#[command(name = "guchopa-analysis", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print the measurements behind the difficulty tiers as Markdown
    Report(Box<ReportArgs>),
    /// Print the measurements of one puzzle in the text format
    Puzzle(PuzzleArgs),
}

#[derive(Debug, Args)]
struct ReportArgs {
    /// Parts of the report: ladder, minimal, limits, yield, techniques,
    /// what-if, comfort, texture or times, of which the three-hand game has
    /// yield and times [default: all but times]
    #[arg(value_name = "PART", value_parser = parse_part)]
    parts: Vec<Part>,

    /// The game: 2 for rock and paper, 3 for rock, paper and scissors
    #[arg(long, value_name = "2|3", default_value = "2", value_parser = parse_hands)]
    hands: Hands,

    /// Add the times, which depend on the machine
    #[arg(long)]
    times: bool,

    /// Write the report between the two marker lines of a document instead
    /// of to standard output
    #[arg(long, value_name = "FILE", conflicts_with = "parts")]
    write: Option<PathBuf>,

    /// Make every sample tiny, for a look at the form of the report
    #[arg(long)]
    quick: bool,

    /// Board sizes [default: those that the generator offers]
    #[arg(long, value_name = "N,...", value_delimiter = ',')]
    sizes: Vec<u8>,

    /// Styles [default: mixed,sign-heavy,classic]
    #[arg(long, value_name = "STYLE,...", value_delimiter = ',', value_parser = scope::parse_style)]
    styles: Vec<Style>,

    /// First seed of every sample
    #[arg(long, value_name = "U64", default_value_t = 0)]
    first_seed: u64,

    /// Threads that share the work; the report does not depend on it
    /// [default: as many as the machine runs at once]
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
    threads: Option<u16>,

    #[command(flatten)]
    amounts: AmountArgs,
}

/// The sizes of the samples. Those that depend on the size of the board
/// are up to three numbers: for the boards up to 6x6, for 8x8 and for
/// larger ones; the last number that is given holds for the rest.
#[derive(Debug, Args)]
struct AmountArgs {
    /// Minimal puzzles for every size and style
    #[arg(long, value_name = "N,...")]
    minimal: Option<PerSize>,

    /// Attempts for every size, style and difficulty
    #[arg(long, value_name = "N,...")]
    attempts: Option<PerSize>,

    /// Puzzles for every request that the generator offers
    #[arg(long, value_name = "N,...")]
    puzzles: Option<PerSize>,

    /// Easy and medium puzzles that are played in random orders, for every
    /// size and style, with comfort and as many without
    #[arg(long, value_name = "N,...")]
    played: Option<PerSize>,

    /// Random orders of play on each of these puzzles
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u64).range(1..))]
    orders: Option<u64>,

    /// Seeds that are timed for every line of the times
    #[arg(long, value_name = "N,...")]
    timed: Option<PerSize>,
}

#[derive(Debug, Args)]
struct PuzzleArgs {
    /// File with the puzzle; standard input when omitted or `-`
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,
}

/// Reads the name of a part of the report.
fn parse_part(text: &str) -> Result<Part, String> {
    Part::from_name(text).ok_or_else(|| {
        let names = Part::ALL.map(Part::name);
        format!("the parts are {}", markdown::enumerated(&names))
    })
}

/// Reads the number of hands of a game.
fn parse_hands(text: &str) -> Result<Hands, String> {
    let count = text.parse().ok();
    count
        .and_then(Hands::from_count)
        .ok_or_else(|| String::from("the games have 2 and 3 hands"))
}

impl ReportArgs {
    /// Refuses what the game does not have: a size of which no full board
    /// can be drawn, and a part of the report that is not made for it.
    fn check(&self) -> Result<(), AnalysisError> {
        let hands = self.hands;
        let is_measured = |&size: &u8| scope::is_measured(Rules { hands }, size);
        if !self.sizes.iter().all(is_measured) {
            return Err(AnalysisError::Size(hands));
        }
        match self.parts.iter().find(|part| !part.serves(hands)) {
            Some(&part) => Err(AnalysisError::Part(part, hands)),
            None => Ok(()),
        }
    }

    /// What the report covers.
    fn scope(&self) -> Scope {
        let rules = Rules { hands: self.hands };
        let mut sizes = match &self.sizes[..] {
            [] => scope::default_sizes(rules).to_vec(),
            sizes => sizes.to_vec(),
        };
        sizes.sort_unstable();
        sizes.dedup();
        let asked = |style: &Style| self.styles.is_empty() || self.styles.contains(style);
        let default = if self.quick {
            Amounts::QUICK
        } else {
            Amounts::FULL
        };
        let AmountArgs {
            minimal,
            attempts,
            puzzles,
            played,
            orders,
            timed,
        } = self.amounts;
        Scope {
            rules,
            sizes,
            styles: Style::ALL.into_iter().filter(asked).collect(),
            first_seed: self.first_seed,
            threads: self.threads.map_or_else(
                || thread::available_parallelism().map_or(1, usize::from),
                usize::from,
            ),
            amounts: Amounts {
                minimal: minimal.unwrap_or(default.minimal),
                attempts: attempts.unwrap_or(default.attempts),
                puzzles: puzzles.unwrap_or(default.puzzles),
                played: played.unwrap_or(default.played),
                orders: orders.unwrap_or(default.orders),
                timed: timed.unwrap_or(default.timed),
            },
        }
    }

    /// The parts of the report. Unless some are named, these are the ones
    /// that the game has.
    fn parts(&self) -> Vec<Part> {
        let mut parts = self.parts.clone();
        if parts.is_empty() {
            let untimed = Part::ALL.into_iter().filter(|part| !part.is_timed());
            parts.extend(untimed.filter(|part| part.serves(self.hands)));
        }
        if self.times {
            parts.extend(Part::ALL.into_iter().filter(|part| part.is_timed()));
        }
        parts
    }

    /// The arguments that give the same report again, each with a space in
    /// front. What does not show in the report is left out: the number of
    /// threads and the document that it is written to.
    fn repeated(&self) -> String {
        let mut text = String::new();
        let mut add = |argument: &dyn fmt::Display| text += &format!(" {argument}");
        for part in &self.parts {
            add(&part.name());
        }
        if self.hands != Hands::Two {
            add(&format_args!("--hands {}", self.hands));
        }
        if self.times {
            add(&"--times");
        }
        if self.quick {
            add(&"--quick");
        }
        if !self.sizes.is_empty() {
            let sizes: Vec<String> = self.sizes.iter().map(u8::to_string).collect();
            add(&format_args!("--sizes {}", sizes.join(",")));
        }
        if !self.styles.is_empty() {
            let styles: Vec<&str> = self.styles.iter().map(|style| style.name()).collect();
            add(&format_args!("--styles {}", styles.join(",")));
        }
        if self.first_seed != 0 {
            add(&format_args!("--first-seed {}", self.first_seed));
        }
        let amounts = &self.amounts;
        for (name, amount) in [
            ("minimal", amounts.minimal),
            ("attempts", amounts.attempts),
            ("puzzles", amounts.puzzles),
            ("played", amounts.played),
            ("timed", amounts.timed),
        ] {
            if let Some(amount) = amount {
                add(&format_args!("--{name} {amount}"));
            }
        }
        if let Some(orders) = amounts.orders {
            add(&format_args!("--orders {orders}"));
        }
        text
    }
}

/// The reason why a command failed, as it is shown to the user.
#[derive(Debug)]
enum AnalysisError {
    /// A file or a stream could not be read or written. The text names it.
    Io(String, io::Error),
    /// The document does not have the two marker lines. The first text
    /// names the document.
    Document(String, String),
    /// The input is not a puzzle. The text names the input.
    Parse(String, ParseError),
    /// No full boards of a size can be drawn in the game with this number of
    /// hands.
    Size(Hands),
    /// A part of the report is not made for the game with this number of
    /// hands.
    Part(Part, Hands),
    /// The puzzle belongs to a game that the program does not describe.
    UnsupportedGame(Hands),
    /// The puzzle contradicts itself.
    NoSolution,
    /// The puzzle has at least two solutions.
    ManySolutions,
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalysisError::Io(name, error) => write!(f, "{name}: {error}"),
            AnalysisError::Document(name, error) => write!(f, "{name}: {error}"),
            AnalysisError::Parse(name, error) => write!(f, "{name}: {error}"),
            AnalysisError::Size(hands) => {
                let sizes = sampled_sizes(Rules { hands: *hands });
                let sizes: Vec<String> = sizes.iter().map(u8::to_string).collect();
                let sizes = markdown::enumerated(&sizes);
                write!(f, "the sizes are {sizes} with {hands} hands")
            }
            AnalysisError::Part(part, hands) => {
                let served = Part::ALL.into_iter().filter(|part| part.serves(*hands));
                let served: Vec<&str> = served.map(Part::name).collect();
                let (part, served) = (part.name(), markdown::enumerated(&served));
                write!(
                    f,
                    "the part {part} is not made with {hands} hands yet; the parts are {served}"
                )
            }
            AnalysisError::UnsupportedGame(hands) => {
                write!(f, "puzzles with {hands} hands are not supported yet")
            }
            AnalysisError::NoSolution => f.write_str("the puzzle has no solution"),
            AnalysisError::ManySolutions => f.write_str("the puzzle has more than one solution"),
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Report(args) => report(&args),
        Command::Puzzle(args) => puzzle(&args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("guchopa-analysis: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs `guchopa-analysis report`.
fn report(args: &ReportArgs) -> Result<(), AnalysisError> {
    args.check()?;
    let make = || report::report(&args.scope(), &args.parts(), &args.repeated());
    let Some(path) = &args.write else {
        return print(&make());
    };
    let name = path.display().to_string();
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|error| AnalysisError::Io(name.clone(), error))
    };
    let insert = |document: &str, part: &str| {
        document::with_part(document, part)
            .map_err(|error| AnalysisError::Document(name.clone(), error))
    };
    // A document without the markers is refused before minutes of work.
    insert(&read(path)?, "")?;
    let part = make();
    // The document may have been edited in the meantime.
    let document = insert(&read(path)?, &part)?;
    fs::write(path, document).map_err(|error| AnalysisError::Io(name.clone(), error))
}

/// Runs `guchopa-analysis puzzle`.
fn puzzle(args: &PuzzleArgs) -> Result<(), AnalysisError> {
    let (name, text) = read_input(args.file.as_deref())?;
    let puzzle: Puzzle = text
        .parse()
        .map_err(|error| AnalysisError::Parse(name, error))?;
    // The description goes by the techniques of the two-hand game, whatever
    // the solver knows.
    let hands = puzzle.rules().hands;
    if hands != Hands::Two {
        return Err(AnalysisError::UnsupportedGame(hands));
    }
    // The logic solver cannot tell a puzzle with several solutions from one
    // that is too hard for it.
    match ExactSolver::new().uniqueness(&puzzle) {
        Uniqueness::Unique(_) => print(&case::describe(&puzzle)),
        Uniqueness::NoSolution => Err(AnalysisError::NoSolution),
        Uniqueness::Multiple => Err(AnalysisError::ManySolutions),
    }
}

/// Reads the whole input: the file, or standard input when there is no
/// file or the file is `-`. Returns the name of the input for messages
/// next to its text.
fn read_input(file: Option<&Path>) -> Result<(String, String), AnalysisError> {
    let (name, text) = match file.filter(|path| *path != Path::new("-")) {
        Some(path) => (path.display().to_string(), fs::read_to_string(path)),
        None => {
            let mut text = String::new();
            let read = io::stdin().read_to_string(&mut text);
            (String::from("standard input"), read.map(|_| text))
        }
    };
    match text {
        Ok(text) => Ok((name, text)),
        Err(error) => Err(AnalysisError::Io(name, error)),
    }
}

/// Writes `text` to standard output. A reader that closes the pipe early,
/// such as `head`, has seen what it wanted; that is no failure.
fn print(text: &str) -> Result<(), AnalysisError> {
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(AnalysisError::Io(String::from("standard output"), error))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;
    use crate::making::{THREE, TWO};

    /// The arguments of `report` as the program reads them.
    fn report_args(arguments: &str) -> ReportArgs {
        let arguments = ["guchopa-analysis", "report"]
            .into_iter()
            .chain(arguments.split_whitespace());
        match Cli::parse_from(arguments).command {
            Command::Report(args) => *args,
            Command::Puzzle(_) => panic!("the arguments ask for a report"),
        }
    }

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn a_report_covers_what_is_offered_unless_it_is_told_otherwise() {
        let scope = report_args("").scope();
        assert_eq!(scope.rules, TWO);
        assert_eq!(scope.sizes, scope::default_sizes(TWO));
        assert_eq!(scope.styles, Style::ALL);
        assert_eq!(scope.first_seed, 0);
        assert!(scope.threads >= 1);
        assert_eq!(scope.amounts, Amounts::FULL);
        assert_eq!(report_args("--quick").scope().amounts, Amounts::QUICK);

        let args = "--sizes 10,6,10 --styles classic,mixed --attempts 7,5 --orders 3 --threads 2";
        let scope = report_args(args).scope();
        assert_eq!(scope.sizes, [6, 10]);
        assert_eq!(scope.styles, [Style::Mixed, Style::Classic]);
        assert_eq!(scope.threads, 2);
        let amounts = Amounts {
            attempts: PerSize([7, 5, 5]),
            orders: 3,
            ..Amounts::FULL
        };
        assert_eq!(scope.amounts, amounts);
    }

    #[test]
    fn the_game_of_a_report_has_two_hands_unless_it_is_told_otherwise() {
        assert_eq!(report_args("--hands 2").scope(), report_args("").scope());
        let args = report_args("--hands 3");
        assert_eq!(args.scope().rules, THREE);
        assert_eq!(args.scope().sizes, scope::default_sizes(THREE));
        assert_eq!(args.scope().amounts, Amounts::FULL);
        // The three-hand game has the part on the yield and the times.
        assert_eq!(args.parts(), [Part::Yield]);
        let parts = report_args("--hands 3 --times").parts();
        assert_eq!(parts, [Part::Yield, Part::Times]);
    }

    #[test]
    fn a_report_is_refused_when_the_game_does_not_have_what_it_covers() {
        let refusal = |arguments: &str| {
            let refused = report_args(arguments).check();
            refused.map_err(|error| error.to_string())
        };
        assert_eq!(refusal("--sizes 4,6,10,16"), Ok(()));
        assert_eq!(refusal("--hands 3 --sizes 6,9,12 yield --times"), Ok(()));
        let sizes = "the sizes are 4, 6, 8, 10, 12, 14 and 16 with 2 hands";
        assert_eq!(refusal("--sizes 6,9"), Err(String::from(sizes)));
        let sizes = "the sizes are 6, 9 and 12 with 3 hands";
        assert_eq!(refusal("--hands 3 --sizes 6,8"), Err(String::from(sizes)));
        for part in Part::ALL {
            assert_eq!(refusal(part.name()), Ok(()));
            let served = [Part::Yield, Part::Times].contains(&part);
            let expected = format!(
                "the part {} is not made with 3 hands yet; the parts are yield and times",
                part.name()
            );
            let answer = refusal(&format!("yield {} --hands 3", part.name()));
            assert_eq!(answer, if served { Ok(()) } else { Err(expected) });
        }
    }

    #[test]
    fn the_times_are_only_there_when_they_are_asked_for() {
        assert!(!report_args("").parts().contains(&Part::Times));
        assert_eq!(report_args("").parts().len(), Part::ALL.len() - 1);
        assert_eq!(report_args("--times").parts(), Part::ALL);
        assert_eq!(report_args("ladder").parts(), [Part::Ladder]);
        let parts = report_args("ladder --times").parts();
        assert_eq!(parts, [Part::Ladder, Part::Times]);
    }

    #[test]
    fn the_command_of_a_report_gives_the_same_report() {
        for arguments in [
            "",
            "--times",
            "what-if yield --quick",
            "--sizes 8,6 --styles classic --first-seed 5",
            "--minimal 9 --attempts 7,5 --puzzles 7,5,3 --played 1,2 --timed 4 --orders 6",
            "--hands 3 --quick --times",
            "yield --hands 3 --sizes 9 --attempts 300",
        ] {
            let args = report_args(arguments);
            let again = report_args(&args.repeated());
            assert_eq!(again.scope(), args.scope(), "{arguments}");
            assert_eq!(again.parts(), args.parts(), "{arguments}");
            assert_eq!(again.repeated(), args.repeated());
        }
        // What does not show in the report is no part of its command, and
        // neither is the game that a report has anyway.
        assert_eq!(report_args("--threads 3 --write file.md").repeated(), "");
        assert_eq!(report_args("--hands 2").repeated(), "");
        assert_eq!(report_args("--hands 3").repeated(), " --hands 3");
    }

    #[test]
    fn the_readme_tells_the_defaults() {
        let (full, quick) = (Amounts::FULL, Amounts::QUICK);
        let numbers = |amounts: Amounts| {
            [
                ("minimal", amounts.minimal.to_string()),
                ("attempts", amounts.attempts.to_string()),
                ("puzzles", amounts.puzzles.to_string()),
                ("played", amounts.played.to_string()),
                ("orders", amounts.orders.to_string()),
                ("timed", amounts.timed.to_string()),
            ]
        };
        for ((name, full), (_, quick)) in numbers(full).into_iter().zip(numbers(quick)) {
            let start = format!("| `--{name}` | ");
            let end = format!(" | `{full}` | `{quick}` |");
            let mut lines = include_str!("../README.md").lines();
            assert!(
                lines.any(|line| line.starts_with(&start) && line.ends_with(&end)),
                "{start}...{end}"
            );
        }
    }
}

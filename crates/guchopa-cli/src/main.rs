#![doc = include_str!("../README.md")]

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Args, Parser, Subcommand, ValueEnum};
use guchopa_core::{Board, Cell, Hands, ParseError, Puzzle, Rules, Solution};
use guchopa_generator::{
    GENERATOR_VERSION, GenerateError, GeneratorParams, Stats, Style, capabilities, generate_seeded,
};
use guchopa_solver::logic::{
    Action, Difficulty, HintError, InvalidBoard, LogicSolver, Unsupported,
};
use guchopa_solver::{ExactSolver, Uniqueness};
use serde::Serialize;

mod explain;
mod notes;

use notes::NotesError;

/// Generates, solves and rates guchopa logic puzzles and gives hints.
#[derive(Debug, Parser)]
#[command(name = "guchopa", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Generate a puzzle with exactly one solution
    Generate(GenerateArgs),
    /// Solve a puzzle in the text format
    Solve(SolveArgs),
    /// Rate the difficulty of a puzzle in the text format
    Rate(RateArgs),
    /// Give a hint for a board of a puzzle in the text format
    Hint(HintArgs),
}

#[derive(Debug, Args)]
struct GenerateArgs {
    /// Number of hands in play, which is the game of the puzzle: rock and
    /// paper, or rock, paper and scissors
    #[arg(long, value_enum, default_value_t = HandsArg::Two)]
    hands: HandsArg,

    /// Number of rows and columns of the board: 4, 6, 8, 10 or 12 with two
    /// hands, 6 or 9 with three
    #[arg(long, value_name = "N")]
    size: u8,

    /// Seed of the puzzle; the same seed gives the same puzzle
    /// [default: taken from the clock and printed to standard error]
    #[arg(long, value_name = "U64")]
    seed: Option<u64>,

    /// Which clues the puzzle keeps
    #[arg(long, value_enum, default_value_t = StyleArg::Mixed)]
    style: StyleArg,

    /// How hard the puzzle is: the tier of the hardest technique that it
    /// needs [default: any; the rating is printed to standard error]
    #[arg(long, value_enum)]
    difficulty: Option<DifficultyArg>,

    /// How the puzzle is printed
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

/// The games as values of `--hands`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum HandsArg {
    /// Rock and paper
    #[value(name = "2")]
    Two,
    /// Rock, paper and scissors
    #[value(name = "3")]
    Three,
}

impl From<HandsArg> for Hands {
    fn from(hands: HandsArg) -> Hands {
        match hands {
            HandsArg::Two => Hands::Two,
            HandsArg::Three => Hands::Three,
        }
    }
}

/// The styles of the generator as values of `--style`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StyleArg {
    /// Given hands and signs
    Mixed,
    /// Hardly more than one given hand, and many signs
    SignHeavy,
    /// Given hands and no signs
    Classic,
}

impl From<StyleArg> for Style {
    fn from(style: StyleArg) -> Style {
        match style {
            StyleArg::Mixed => Style::Mixed,
            StyleArg::SignHeavy => Style::SignHeavy,
            StyleArg::Classic => Style::Classic,
        }
    }
}

/// The tiers of the logic solver as values of `--difficulty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum DifficultyArg {
    /// A look at the filled cells and at a sign next to one is enough
    Easy,
    /// Signs have to be combined with the count of a line
    Medium,
    /// A whole line has to be thought through or, with three hands, a chain
    /// of signs
    Hard,
    /// A line has to be thought through with more to keep in view, but no
    /// hand has to be tried
    Expert,
    /// A hand has to be tried and followed until it fails; made with two hands
    /// only
    Master,
}

impl From<DifficultyArg> for Difficulty {
    fn from(difficulty: DifficultyArg) -> Difficulty {
        match difficulty {
            DifficultyArg::Easy => Difficulty::Easy,
            DifficultyArg::Medium => Difficulty::Medium,
            DifficultyArg::Hard => Difficulty::Hard,
            DifficultyArg::Expert => Difficulty::Expert,
            DifficultyArg::Master => Difficulty::Master,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    /// The puzzle in the text format; its rating goes to standard error
    Text,
    /// The puzzle, its solution, its rating, the seed, the style and
    /// statistics as JSON
    Json,
}

#[derive(Debug, Args)]
struct SolveArgs {
    /// File with the puzzle; standard input when omitted or `-`
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,

    /// Print the number of solutions, counted up to LIMIT, instead of the
    /// solution
    #[arg(long, value_name = "LIMIT", value_parser = clap::value_parser!(u64).range(1..))]
    count: Option<u64>,
}

#[derive(Debug, Args)]
struct RateArgs {
    /// File with the puzzle; standard input when omitted or `-`
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,

    /// List every step of the solution
    #[arg(long)]
    steps: bool,
}

#[derive(Debug, Args)]
struct HintArgs {
    /// File with the puzzle; standard input when omitted or `-`
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,

    /// File with the board of the player, in the text format of a puzzle:
    /// the givens together with the entries [default: the givens alone]
    #[arg(long, value_name = "FILE")]
    board: Option<PathBuf>,

    /// File with the notes of the player for a puzzle of the three-hand
    /// game: a line for every row of the board with a token for every cell,
    /// which is `.` or the hands that are still possible there, such as `RP`.
    /// With two hands the file is not read
    #[arg(long, value_name = "FILE")]
    notes: Option<PathBuf>,

    /// How the hint is printed
    #[arg(long, value_enum, default_value_t = HintFormat::Text)]
    format: HintFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum HintFormat {
    /// The hint in words
    Text,
    /// The hint as JSON, as a web page reads it
    Json,
}

/// What `generate --format json` prints.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateOutput<'a> {
    puzzle: &'a Puzzle,
    solution: &'a Solution,
    /// The rating of the puzzle.
    difficulty: Difficulty,
    /// The seed in decimal digits: JSON numbers cannot hold every `u64`.
    seed: String,
    style: Style,
    stats: Stats,
    generator_version: u32,
}

/// The reason why a command failed, as it is shown to the user.
#[derive(Debug)]
enum CliError {
    /// The generator refused a request for a puzzle of the game with so many
    /// hands.
    Generate(Hands, GenerateError),
    /// A file or a stream could not be read or written. The text names it.
    Io(String, io::Error),
    /// The input is not a puzzle. The text names the input.
    Parse(String, ParseError),
    /// The logic solver does not know the game of the puzzle.
    Unsupported(Unsupported),
    /// The puzzle contradicts itself.
    NoSolution,
    /// The puzzle has at least two solutions.
    ManySolutions,
    /// The board is not a board of the puzzle.
    Board(InvalidBoard),
    /// The notes do not fit the board. The text names the input.
    Notes(String, NotesError),
    /// Two inputs, named here, are to be read from standard input.
    TwoFromStandardInput(&'static str, &'static str),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Generate(hands, error) => write!(f, "{error}\n{}", offered(*hands)),
            CliError::Io(name, error) => write!(f, "{name}: {error}"),
            CliError::Parse(name, error) => write!(f, "{name}: {error}"),
            CliError::Unsupported(unsupported) => unsupported.fmt(f),
            CliError::NoSolution => f.write_str("the puzzle has no solution"),
            CliError::ManySolutions => f.write_str("the puzzle has more than one solution"),
            CliError::Board(invalid) => invalid.fmt(f),
            CliError::Notes(name, error) => write!(f, "{name}: {error}"),
            CliError::TwoFromStandardInput(one, other) => {
                write!(f, "{one} and {other} cannot both come from standard input")
            }
        }
    }
}

/// What `generate` offers for a game, for the message about a request that it
/// does not serve: a line for every board size with its styles and, for each
/// style, the difficulties that can be asked for.
fn offered(hands: Hands) -> String {
    let mut text = String::from("offered:");
    let mut last = None;
    let of_the_game = capabilities()
        .iter()
        .filter(|entry| entry.rules.hands == hands);
    for entry in of_the_game {
        if last == Some(entry.size) {
            text += ";";
        } else {
            text += &format!("\n  size {}:", entry.size);
            last = Some(entry.size);
        }
        text += &format!(" {} (", entry.style);
        for (i, difficulty) in entry.difficulties.iter().enumerate() {
            let separator = if i == 0 { "" } else { ", " };
            text += &format!("{separator}{difficulty}");
        }
        text += ")";
    }
    text
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Generate(args) => generate(&args),
        Command::Solve(args) => solve(&args),
        Command::Rate(args) => rate(&args),
        Command::Hint(args) => hint(&args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("guchopa: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs `guchopa generate`.
fn generate(args: &GenerateArgs) -> Result<(), CliError> {
    let hands = Hands::from(args.hands);
    let style = Style::from(args.style);
    let params = GeneratorParams {
        style,
        difficulty: args.difficulty.map(Difficulty::from),
        ..GeneratorParams::new(Rules { hands }, args.size)
    };
    let refused = |error| CliError::Generate(hands, error);
    // The request is checked before a seed is chosen and announced.
    if !params.is_offered() {
        return Err(refused(GenerateError::Unsupported {
            rules: params.rules,
            size: params.size,
            style: params.style,
            difficulty: params.difficulty,
        }));
    }
    let seed = args.seed.unwrap_or_else(|| {
        let seed = seed_from_clock();
        eprintln!("seed: {seed}");
        seed
    });
    let generated = generate_seeded(seed, &params).map_err(refused)?;
    match args.format {
        Format::Text => {
            // Standard output holds the puzzle and nothing else, so that
            // it can be piped into the other commands.
            eprintln!("difficulty: {}", generated.difficulty);
            print(&generated.puzzle)
        }
        Format::Json => {
            let output = GenerateOutput {
                puzzle: &generated.puzzle,
                solution: &generated.solution,
                difficulty: generated.difficulty,
                seed: seed.to_string(),
                style,
                stats: generated.stats,
                generator_version: GENERATOR_VERSION,
            };
            let json = serde_json::to_string(&output)
                .expect("the output has text keys and no value that cannot be written");
            print(&json)
        }
    }
}

/// A seed for a puzzle that nobody asked a seed for: the nanoseconds of
/// the clock since 1970, of which the lowest 64 bits are kept.
fn seed_from_clock() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    // The cast keeps the low bits, which change the fastest.
    nanos as u64
}

/// Runs `guchopa solve`.
fn solve(args: &SolveArgs) -> Result<(), CliError> {
    let puzzle = read_puzzle(args.file.as_deref())?;
    let solver = ExactSolver::new();
    if let Some(limit) = args.count {
        // A limit beyond the address space is as good as none.
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        return print(&solver.count(&puzzle, limit));
    }
    match solver.uniqueness(&puzzle) {
        Uniqueness::Unique(solution) => print(&solution),
        Uniqueness::NoSolution => Err(CliError::NoSolution),
        Uniqueness::Multiple => Err(CliError::ManySolutions),
    }
}

/// Runs `guchopa rate`.
fn rate(args: &RateArgs) -> Result<(), CliError> {
    let puzzle = read_puzzle(args.file.as_deref())?;
    // The logic solver cannot tell a puzzle with several solutions from
    // one that is too hard for it, so the exact solver looks first.
    match ExactSolver::new().uniqueness(&puzzle) {
        Uniqueness::Unique(_) => {}
        Uniqueness::NoSolution => return Err(CliError::NoSolution),
        Uniqueness::Multiple => return Err(CliError::ManySolutions),
    }
    let result = LogicSolver::default()
        .solve_with_difficulty(&puzzle)
        .map_err(CliError::Unsupported)?;

    let mut report = match result.difficulty {
        Some(difficulty) => format!("difficulty: {difficulty}\n"),
        None => String::from("difficulty: unrated\n"),
    };
    report += &format!("steps: {}", result.steps.len());
    if result.difficulty.is_none() {
        // The steps of an unrated puzzle end on a board with empty cells.
        // With three hands a step can rule a hand out and fill nothing.
        let actions = result.steps.iter().flat_map(|step| &step.actions);
        let filled = actions.filter(|action| matches!(action, Action::Place { .. }));
        let empty = Cell::count(puzzle.size()) - puzzle.givens().count() - filled.count();
        report += &format!(" ({empty} cells left empty)");
    }
    let hands = puzzle.rules().hands;
    let width = explain::name_width(hands);
    for (technique, count) in explain::technique_counts(hands, &result.steps) {
        report += &format!("\n  {technique:<width$} {count:>3}");
    }
    if args.steps && !result.steps.is_empty() {
        report += "\n";
        for (index, step) in result.steps.iter().enumerate() {
            report += &format!("\n{}", explain::step_line(hands, index + 1, step));
        }
    }
    print(&report)
}

/// Runs `guchopa hint`.
fn hint(args: &HintArgs) -> Result<(), CliError> {
    // Standard input is also the puzzle that is not named.
    let puzzle = Some(args.file.as_deref().unwrap_or(Path::new("-")));
    let inputs = [
        ("the puzzle", puzzle),
        ("the board", args.board.as_deref()),
        ("the notes", args.notes.as_deref()),
    ];
    let mut piped = inputs
        .into_iter()
        .filter(|(_, file)| *file == Some(Path::new("-")));
    if let (Some((one, _)), Some((other, _))) = (piped.next(), piped.next()) {
        return Err(CliError::TwoFromStandardInput(one, other));
    }
    let puzzle = read_puzzle(args.file.as_deref())?;
    let mut board = match &args.board {
        // A board is drawn like a puzzle. Its hands are the cells of the
        // board; the signs belong to the puzzle and are not read here.
        Some(path) => {
            let (name, text) = read_input(Some(path))?;
            let drawn: Puzzle = text.parse().map_err(|error| CliError::Parse(name, error))?;
            Board::new(drawn.givens().clone())
        }
        None => Board::new(puzzle.givens().clone()),
    };
    // The notes of the two-hand game say nothing to the solver, so they are
    // not read here either.
    if let (Some(path), Hands::Three) = (&args.notes, puzzle.rules().hands) {
        if board.size() != puzzle.size() {
            return Err(CliError::Board(InvalidBoard::Size {
                board: board.size(),
                puzzle: puzzle.size(),
            }));
        }
        let (name, text) = read_input(Some(path))?;
        notes::read(&text, &mut board).map_err(|error| CliError::Notes(name, error))?;
    }
    let hint = LogicSolver::default()
        .hint(&puzzle, &board)
        .map_err(|error| match error {
            HintError::Unsupported(unsupported) => CliError::Unsupported(unsupported),
            HintError::InvalidBoard(invalid) => CliError::Board(invalid),
            HintError::NoSolution => CliError::NoSolution,
            HintError::NotUnique => CliError::ManySolutions,
        })?;
    match args.format {
        HintFormat::Text => print(&explain::hint_text(&puzzle, &board, &hint)),
        HintFormat::Json => {
            let json = serde_json::to_string(&hint)
                .expect("the hint has text keys and no value that cannot be written");
            print(&json)
        }
    }
}

/// Reads a puzzle in the text format from the file, or from standard
/// input. The puzzle names its game.
fn read_puzzle(file: Option<&Path>) -> Result<Puzzle, CliError> {
    let (name, text) = read_input(file)?;
    text.parse().map_err(|error| CliError::Parse(name, error))
}

/// Reads the whole input: the file, or standard input when there is no
/// file or the file is `-`. Returns the name of the input for messages
/// next to its text.
fn read_input(file: Option<&Path>) -> Result<(String, String), CliError> {
    match file.filter(|path| *path != Path::new("-")) {
        Some(path) => {
            let name = path.display().to_string();
            match fs::read_to_string(path) {
                Ok(text) => Ok((name, text)),
                Err(error) => Err(CliError::Io(name, error)),
            }
        }
        None => {
            let name = String::from("standard input");
            let mut text = String::new();
            match io::stdin().read_to_string(&mut text) {
                Ok(_) => Ok((name, text)),
                Err(error) => Err(CliError::Io(name, error)),
            }
        }
    }
}

/// Writes `value` and a line break to standard output.
///
/// A reader that closes the pipe early, such as `head`, has seen what it
/// wanted; that is not reported as an error.
fn print(value: &dyn fmt::Display) -> Result<(), CliError> {
    let mut stdout = io::stdout().lock();
    match writeln!(stdout, "{value}").and_then(|()| stdout.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(CliError::Io(String::from("standard output"), error))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn the_values_of_the_style_option_are_the_names_of_the_styles() {
        let variants = StyleArg::value_variants();
        assert_eq!(variants.len(), Style::ALL.len());
        for (&variant, style) in variants.iter().zip(Style::ALL) {
            assert_eq!(Style::from(variant), style);
            let value = variant.to_possible_value().unwrap();
            assert_eq!(value.get_name(), style.name());
        }
    }

    #[test]
    fn the_values_of_the_hands_option_are_the_numbers_of_hands() {
        let variants = HandsArg::value_variants();
        let games = [Hands::Two, Hands::Three];
        assert_eq!(variants.len(), games.len());
        for (&variant, hands) in variants.iter().zip(games) {
            assert_eq!(Hands::from(variant), hands);
            let value = variant.to_possible_value().unwrap();
            assert_eq!(value.get_name(), hands.to_string());
        }
    }

    /// What the program offers with two hands, as its messages list it.
    const OFFERED: &str = "\
offered:
  size 4: mixed (easy, medium, expert); sign-heavy (easy, medium, expert); classic (easy)
  size 6: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium)
  size 8: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, expert)
  size 10: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, hard, expert, master)
  size 12: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, hard, expert, master)";

    /// What it offers with three.
    const OFFERED_WITH_THREE_HANDS: &str = "\
offered:
  size 6: mixed (easy, medium, hard, expert); \
sign-heavy (easy, medium, hard, expert); classic (easy)
  size 9: mixed (easy, medium, hard, expert); \
sign-heavy (easy, medium, hard, expert); classic (easy, hard, expert)";

    #[test]
    fn the_values_of_the_difficulty_option_are_the_names_of_the_tiers() {
        let variants = DifficultyArg::value_variants();
        assert_eq!(variants.len(), Difficulty::ALL.len());
        for (&variant, difficulty) in variants.iter().zip(Difficulty::ALL) {
            assert_eq!(Difficulty::from(variant), difficulty);
            let value = variant.to_possible_value().unwrap();
            assert_eq!(value.get_name(), difficulty.name());
        }
    }

    #[test]
    fn the_list_of_what_is_offered_has_a_line_for_every_size_of_the_game() {
        assert_eq!(offered(Hands::Two), OFFERED);
        assert_eq!(offered(Hands::Three), OFFERED_WITH_THREE_HANDS);
    }

    #[test]
    fn error_messages() {
        let two = Rules { hands: Hands::Two };
        let unsupported = |hands, size| {
            let rules = Rules { hands };
            let error = GenerateError::Unsupported {
                rules,
                size,
                style: Style::Mixed,
                difficulty: None,
            };
            CliError::Generate(hands, error).to_string()
        };
        assert_eq!(
            unsupported(Hands::Two, 14),
            format!("puzzles of size 14 with 2 hands are not offered\n{OFFERED}")
        );
        assert_eq!(
            unsupported(Hands::Three, 12),
            format!("puzzles of size 12 with 3 hands are not offered\n{OFFERED_WITH_THREE_HANDS}")
        );
        let unreached = GenerateError::TargetNotReached {
            target: Difficulty::Hard,
            attempts: 300,
            ratings: [20, 280, 0, 0, 0],
        };
        let unreached = CliError::Generate(Hands::Two, unreached);
        assert_eq!(
            unreached.to_string(),
            format!("none of 300 puzzles was rated hard (20 easy, 280 medium)\n{OFFERED}")
        );
        let parse = "+---+".parse::<Puzzle>().unwrap_err();
        let parse = CliError::Parse(String::from("puzzle.txt"), parse);
        assert!(
            parse
                .to_string()
                .starts_with("puzzle.txt: line 1, column 1: ")
        );
        assert_eq!(
            CliError::Unsupported(Unsupported { rules: two }).to_string(),
            "the logic solver does not support the game with 2 hands"
        );
        assert_eq!(
            CliError::NoSolution.to_string(),
            "the puzzle has no solution"
        );
        assert_eq!(
            CliError::ManySolutions.to_string(),
            "the puzzle has more than one solution"
        );
        let board = CliError::Board(InvalidBoard::Size {
            board: 4,
            puzzle: 6,
        });
        assert_eq!(
            board.to_string(),
            "the board has 4 rows and columns, but the puzzle has 6"
        );
        assert_eq!(
            CliError::TwoFromStandardInput("the puzzle", "the board").to_string(),
            "the puzzle and the board cannot both come from standard input"
        );
    }
}

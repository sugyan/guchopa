//! The engine as a web page calls it: the requests and the answers in
//! the JSON shapes of the engine contract, and the functions between them.
//!
//! Nothing here knows WebAssembly. A call has two layers:
//!
//! - [`generate`], [`hint`], [`solve`] and [`info`] take a request that was
//!   read and return an answer as a Rust value;
//! - [`serve_generate`], [`serve_hint`], [`serve_solve`] and [`serve_info`]
//!   read the request from any data format of `serde` and write the answer
//!   to any, so that the bindings and the tests go through the same code.
//!   The bindings pass JavaScript values, the tests pass JSON.
//!
//! Every failure is an [`EngineError`] with one of the codes of the
//! contract.
//!
//! # Reading
//!
//! Requests are read strictly, like every value of the crates below: a
//! request is a map with exactly its fields. A list of the field values, a
//! field that is missing, of another type or unknown, and `null` in the
//! place of an optional field are all refused with the code
//! `invalid-request`. A misspelt `difficulty` therefore never means "any
//! difficulty".

use std::fmt;
use std::marker::PhantomData;

use guchopa_core::{Board, Cell, HandSet, Hands, Puzzle, Rules, Solution};
use guchopa_generator::{
    Capability, GENERATOR_VERSION, GenerateError, GeneratorParams, Stats, Style, capabilities,
    generate_seeded,
};
use guchopa_solver::logic::{Difficulty, Hint, HintError, LogicSolver, Technique};
use guchopa_solver::{ExactSolver, Uniqueness};
use serde::de::value::MapAccessDeserializer;
use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
use serde::ser::{Serialize, Serializer};

/// The kind of an [`EngineError`]: what a caller can tell apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCode {
    /// The request is malformed: it is not a map of the fields of the
    /// request, a field has a wrong type or value, the seed is no decimal
    /// number, the size is none of the game, or the board does not belong
    /// to the puzzle.
    InvalidRequest,
    /// The request is well-formed, but the generator does not offer what it
    /// asks for: a size, a style or a difficulty outside of what [`info`]
    /// lists for the game.
    Unsupported,
    /// No attempt of the generator gave a puzzle of the difficulty.
    TargetNotReached,
    /// The puzzle of a hint or the puzzle to solve has no solution.
    NoSolution,
    /// The puzzle of a hint or the puzzle to solve has more than one
    /// solution.
    NotUnique,
    /// The engine failed in a way that is not the fault of the request.
    Internal,
}

impl ErrorCode {
    /// Every code, in the order of the contract.
    pub const ALL: [ErrorCode; 6] = [
        ErrorCode::InvalidRequest,
        ErrorCode::Unsupported,
        ErrorCode::TargetNotReached,
        ErrorCode::NoSolution,
        ErrorCode::NotUnique,
        ErrorCode::Internal,
    ];

    /// The name of the code in the contract, such as `invalid-request`.
    pub const fn name(self) -> &'static str {
        match self {
            ErrorCode::InvalidRequest => "invalid-request",
            ErrorCode::Unsupported => "unsupported",
            ErrorCode::TargetNotReached => "target-not-reached",
            ErrorCode::NoSolution => "no-solution",
            ErrorCode::NotUnique => "not-unique",
            ErrorCode::Internal => "internal",
        }
    }
}

/// The error of every call: `{ "code": "unsupported", "message": "..." }`.
///
/// The code is for the program and the message for a person. The message
/// of a request that could not be read comes from the data format, so it
/// differs between JSON and JavaScript values; the code does not.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
pub struct EngineError {
    /// What went wrong, for the caller to act on.
    pub code: ErrorCode,
    /// What went wrong, in words.
    pub message: String,
}

impl EngineError {
    /// An error with the given code and the text of `message`.
    pub(crate) fn new(code: ErrorCode, message: impl fmt::Display) -> EngineError {
        EngineError {
            code,
            message: message.to_string(),
        }
    }

    /// The error for a request that could not be read or makes no sense.
    pub(crate) fn invalid(message: impl fmt::Display) -> EngineError {
        EngineError::new(ErrorCode::InvalidRequest, message)
    }
}

/// Writes the message.
impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for EngineError {}

/// The request of [`generate`]:
/// `{ "rules": { "hands": 2 }, "size": 6, "seed": "1", "difficulty": "hard", "style": "mixed" }`,
/// where `difficulty` and `style` may be left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GenerateRequest {
    /// The rules of the game.
    pub rules: Rules,
    /// The number of rows and columns of the board.
    pub size: u8,
    /// The seed. In the data it is text, the number in decimal digits
    /// without a sign, a space or a leading zero, because a number of
    /// JavaScript cannot hold every seed.
    pub seed: u64,
    /// The rating that the puzzle has to have, or `None` for any.
    pub difficulty: Option<Difficulty>,
    /// Which clues the puzzle keeps. A request without a style asks for
    /// [`Style::Mixed`].
    pub style: Style,
}

/// The fields of a [`GenerateRequest`] as they are read.
#[derive(serde::Deserialize)]
#[serde(rename = "GenerateRequest", deny_unknown_fields)]
struct GenerateRequestRepr {
    rules: Rules,
    size: u8,
    seed: String,
    #[serde(default, deserialize_with = "present")]
    difficulty: Option<Difficulty>,
    #[serde(default, deserialize_with = "present")]
    style: Option<Style>,
}

impl<'de> Deserialize<'de> for GenerateRequest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<GenerateRequest, D::Error> {
        let repr: GenerateRequestRepr = from_map(deserializer, "a request to generate")?;
        let Some(seed) = parse_seed(&repr.seed) else {
            return Err(de::Error::custom(format_args!(
                "the seed {:?} is not a whole number from 0 to {} in decimal digits",
                repr.seed,
                u64::MAX
            )));
        };
        Ok(GenerateRequest {
            rules: repr.rules,
            size: repr.size,
            seed,
            difficulty: repr.difficulty,
            style: repr.style.unwrap_or_default(),
        })
    }
}

/// The seed that `text` spells: a number from 0 to `u64::MAX` in decimal
/// digits and in the one way to write it, without a sign, a space or a
/// leading zero. Anything else is `None`.
fn parse_seed(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits || leading_zero {
        return None;
    }
    // A number above the largest seed does not parse.
    text.parse().ok()
}

/// The answer of [`generate`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateResult {
    /// The puzzle.
    pub puzzle: Puzzle,
    /// Its solution, as the rows of the board.
    pub solution: Solution,
    /// The rating of the puzzle.
    pub difficulty: Difficulty,
    /// The seed of the request, written as text like there.
    #[serde(serialize_with = "decimal")]
    pub seed: u64,
    /// The style that was used.
    pub style: Style,
    /// The numbers of the givens, of the signs and of the attempts.
    pub stats: Stats,
    /// The version of the generator. A seed gives the same puzzle for as
    /// long as it stays the same.
    pub generator_version: u32,
}

/// Writes a seed as text, in decimal digits.
fn decimal<S: Serializer>(seed: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(seed)
}

/// The request of [`hint`]: `{ "puzzle": ..., "board": ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HintRequest {
    /// The puzzle.
    pub puzzle: Puzzle,
    /// The board of the player: the givens together with the entries.
    pub board: Board,
}

/// The fields of a [`HintRequest`] as they are read.
#[derive(serde::Deserialize)]
#[serde(rename = "HintRequest", deny_unknown_fields)]
struct HintRequestRepr {
    puzzle: Puzzle,
    board: Board,
}

impl<'de> Deserialize<'de> for HintRequest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<HintRequest, D::Error> {
        let HintRequestRepr { puzzle, board } = from_map(deserializer, "a request for a hint")?;
        Ok(HintRequest { puzzle, board })
    }
}

/// The request of [`solve`]: `{ "puzzle": ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolveRequest {
    /// The puzzle.
    pub puzzle: Puzzle,
}

/// The fields of a [`SolveRequest`] as they are read.
#[derive(serde::Deserialize)]
#[serde(rename = "SolveRequest", deny_unknown_fields)]
struct SolveRequestRepr {
    puzzle: Puzzle,
}

impl<'de> Deserialize<'de> for SolveRequest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<SolveRequest, D::Error> {
        let SolveRequestRepr { puzzle } = from_map(deserializer, "a request to solve")?;
        Ok(SolveRequest { puzzle })
    }
}

/// The answer of [`info`]: what the engine is and what it offers.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    /// The version of the engine: the version of this crate.
    pub engine_version: &'static str,
    /// The version of the generator.
    pub generator_version: u32,
    /// The ladder of the two-hand game: every technique with its tier, the
    /// cheapest first. The ladder of the three-hand game is in the
    /// [`GameInfo::techniques`] of that game.
    pub techniques: Vec<TechniqueInfo>,
    /// What [`generate`] offers, game by game.
    pub games: Vec<GameInfo>,
}

/// A technique of a ladder with its tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct TechniqueInfo {
    /// The technique.
    pub technique: Technique,
    /// The tier of the technique: a puzzle that needs it is at least this
    /// hard.
    pub difficulty: Difficulty,
}

/// What [`generate`] offers for one game.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GameInfo {
    /// The rules of the game.
    pub rules: Rules,
    /// The board sizes, in ascending order.
    pub sizes: Vec<SizeInfo>,
    /// The ladder of the game, the cheapest technique first. The three-hand
    /// game has it here. It is left out for the two-hand game, whose ladder
    /// is [`EngineInfo::techniques`]. The ladder is that of the ratings and
    /// of the hints, so it can have a tier that the list of a style lacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub techniques: Option<Vec<TechniqueInfo>>,
}

/// What [`generate`] offers for one board size of a game.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SizeInfo {
    /// The number of rows and columns.
    pub size: u8,
    /// The styles, in the order of [`Style::ALL`].
    pub styles: Vec<StyleInfo>,
}

/// What [`generate`] offers for one style at a board size.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct StyleInfo {
    /// The style.
    pub style: Style,
    /// The difficulties that can be asked for, the easiest first. A puzzle
    /// that was made without a difficulty can have a rating that is not in
    /// this list: any of the five with two hands, and any up to the last of
    /// the list with three.
    pub difficulties: Vec<Difficulty>,
}

/// Makes the puzzle of a request.
///
/// # Errors
///
/// - `invalid-request` when the rules do not allow the size at all;
/// - `unsupported` when the generator does not offer the size, the style or
///   the difficulty for the game: see [`info`];
/// - `target-not-reached` when no attempt gave a puzzle of the difficulty.
pub fn generate(request: &GenerateRequest) -> Result<GenerateResult, EngineError> {
    let GenerateRequest {
        rules,
        size,
        seed,
        difficulty,
        style,
    } = *request;
    rules.check_size(size).map_err(EngineError::invalid)?;
    let params = GeneratorParams {
        rules,
        size,
        style,
        difficulty,
    };
    let generated = generate_seeded(seed, &params).map_err(|error| {
        let code = match error {
            GenerateError::Unsupported { .. } => ErrorCode::Unsupported,
            GenerateError::TargetNotReached { .. } => ErrorCode::TargetNotReached,
        };
        EngineError::new(code, error)
    })?;
    Ok(GenerateResult {
        puzzle: generated.puzzle,
        solution: generated.solution,
        difficulty: generated.difficulty,
        seed,
        style,
        stats: generated.stats,
        generator_version: GENERATOR_VERSION,
    })
}

/// Tells what a player should do next on the board of a request:
/// [`LogicSolver::hint`] with the default limits. It serves every size of
/// both games, whatever [`generate`] offers.
///
/// The notes of the board are checked like its cells. With two hands they are
/// ignored after that; with three they tell the solver which of its own
/// eliminations the player has already. No hint rests on what a note says.
///
/// # Errors
///
/// - `invalid-request` when the board is not a board of the puzzle: it holds
///   a hand that the game does not have, in a cell or in a note, it has
///   another size, or it does not hold every given of the puzzle;
/// - `no-solution` and `not-unique` for a puzzle that does not have exactly
///   one solution.
///
/// They are checked in this order.
pub fn hint(request: &HintRequest) -> Result<Hint, EngineError> {
    let HintRequest { puzzle, board } = request;
    check_hands(puzzle.rules().hands, board)?;
    LogicSolver::default().hint(puzzle, board).map_err(|error| {
        let code = match error {
            HintError::InvalidBoard(_) => ErrorCode::InvalidRequest,
            HintError::Unsupported(_) => ErrorCode::Unsupported,
            HintError::NoSolution => ErrorCode::NoSolution,
            HintError::NotUnique => ErrorCode::NotUnique,
        };
        EngineError::new(code, error)
    })
}

/// Checks that `board` holds the hands of its game only, in its cells and in
/// its notes.
///
/// The solver checks everything else that makes a board one of a puzzle, but
/// it would call scissors in the two-hand game a mistake of the player, and it
/// never looks at the notes of that game.
fn check_hands(hands: Hands, board: &Board) -> Result<(), EngineError> {
    let in_play = HandSet::full(hands);
    for cell in Cell::all(board.size()) {
        let entry = board.get(cell).is_none_or(|hand| hands.contains(hand));
        if !entry || !board.note(cell).is_subset(in_play) {
            // People count rows and columns from 1.
            return Err(EngineError::invalid(format_args!(
                "the board holds a hand that the game with {hands} hands does not have, \
                 in row {}, column {}",
                usize::from(cell.row) + 1,
                usize::from(cell.col) + 1
            )));
        }
    }
    Ok(())
}

/// Finds the solution of the puzzle of a request, for a caller that has a
/// puzzle without its solution; [`generate`] answers with both.
///
/// The exact solver finds it, so a puzzle that no hint leads through to the
/// end has its answer as well. It serves every size of both games.
///
/// # Errors
///
/// `no-solution` and `not-unique` for a puzzle that does not have exactly one
/// solution.
pub fn solve(request: &SolveRequest) -> Result<Solution, EngineError> {
    match ExactSolver::new().uniqueness(&request.puzzle) {
        Uniqueness::Unique(solution) => Ok(solution),
        Uniqueness::NoSolution => Err(EngineError::new(
            ErrorCode::NoSolution,
            HintError::NoSolution,
        )),
        Uniqueness::Multiple => Err(EngineError::new(ErrorCode::NotUnique, HintError::NotUnique)),
    }
}

/// Tells what the engine is and what it offers: its version, the version
/// of the generator, the ladder of each game and the capability table of the
/// generator, grouped by game and by board size.
pub fn info() -> EngineInfo {
    EngineInfo {
        engine_version: env!("CARGO_PKG_VERSION"),
        generator_version: GENERATOR_VERSION,
        techniques: ladder(&Technique::LADDER),
        games: games(capabilities()),
    }
}

/// Every technique of a ladder with its tier.
fn ladder(techniques: &[Technique]) -> Vec<TechniqueInfo> {
    let with_tier = |&technique: &Technique| TechniqueInfo {
        technique,
        difficulty: technique.difficulty(),
    };
    techniques.iter().map(with_tier).collect()
}

/// The entries of a capability table, which is ordered by game, size and
/// style, grouped by game and by size.
fn games(table: &[Capability]) -> Vec<GameInfo> {
    let mut games: Vec<GameInfo> = Vec::new();
    for entry in table {
        if games.last().is_none_or(|game| game.rules != entry.rules) {
            games.push(GameInfo {
                rules: entry.rules,
                sizes: Vec::new(),
                techniques: match entry.rules.hands {
                    Hands::Two => None,
                    Hands::Three => Some(ladder(&Technique::THREE_HAND_LADDER)),
                },
            });
        }
        let sizes = &mut games.last_mut().expect("a game was just added").sizes;
        if sizes.last().is_none_or(|size| size.size != entry.size) {
            sizes.push(SizeInfo {
                size: entry.size,
                styles: Vec::new(),
            });
        }
        let styles = &mut sizes.last_mut().expect("a size was just added").styles;
        styles.push(StyleInfo {
            style: entry.style,
            difficulties: entry.difficulties.to_vec(),
        });
    }
    games
}

/// [`generate`] between two data formats: reads the request from
/// `request` and writes the answer to `serializer`.
///
/// # Errors
///
/// Returns `invalid-request` for a request that cannot be read, the errors
/// of [`generate`], and `internal` if the answer cannot be written.
pub fn serve_generate<'de, D, S>(request: D, serializer: S) -> Result<S::Ok, EngineError>
where
    D: Deserializer<'de>,
    S: Serializer,
{
    let request = GenerateRequest::deserialize(request).map_err(EngineError::invalid)?;
    write(&generate(&request)?, serializer)
}

/// [`hint`] between two data formats: reads the request from `request`
/// and writes the answer to `serializer`.
///
/// # Errors
///
/// Returns `invalid-request` for a request that cannot be read, which
/// includes a puzzle that breaks the rules of its own making, such as a
/// size that the game does not have; the errors of [`hint`]; and
/// `internal` if the answer cannot be written.
pub fn serve_hint<'de, D, S>(request: D, serializer: S) -> Result<S::Ok, EngineError>
where
    D: Deserializer<'de>,
    S: Serializer,
{
    let request = HintRequest::deserialize(request).map_err(EngineError::invalid)?;
    write(&hint(&request)?, serializer)
}

/// [`solve`] between two data formats: reads the request from `request`
/// and writes the answer to `serializer`.
///
/// # Errors
///
/// Returns `invalid-request` for a request that cannot be read, the errors
/// of [`solve`], and `internal` if the answer cannot be written.
pub fn serve_solve<'de, D, S>(request: D, serializer: S) -> Result<S::Ok, EngineError>
where
    D: Deserializer<'de>,
    S: Serializer,
{
    let request = SolveRequest::deserialize(request).map_err(EngineError::invalid)?;
    write(&solve(&request)?, serializer)
}

/// [`info`] for a data format: writes the answer to `serializer`.
///
/// # Errors
///
/// Returns `internal` if the answer cannot be written.
pub fn serve_info<S: Serializer>(serializer: S) -> Result<S::Ok, EngineError> {
    write(&info(), serializer)
}

/// Writes an answer. No answer of the engine holds anything that a format
/// with maps, lists, text and numbers cannot write, so a failure here is
/// the fault of the engine or of the format.
fn write<T: Serialize, S: Serializer>(answer: &T, serializer: S) -> Result<S::Ok, EngineError> {
    answer
        .serialize(serializer)
        .map_err(|error| EngineError::new(ErrorCode::Internal, error))
}

/// Reads a `T` from a map and from nothing else. `what` names the value in
/// the message for anything that is not a map.
///
/// `T` derives `Deserialize` with named fields. On its own, such a type
/// asks the data format for a struct, which is too lenient in two ways: a
/// format may answer with a list of the field values, and it may hand over
/// the declared fields only, so that an unknown field is never seen and
/// never refused. JSON does the first and JavaScript values do the second.
/// Asking for a map leaves no choice.
fn from_map<'de, D, T>(deserializer: D, what: &'static str) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct FromMap<T> {
        what: &'static str,
        value: PhantomData<T>,
    }

    impl<'de, T: Deserialize<'de>> Visitor<'de> for FromMap<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a map with the fields of {}", self.what)
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_map(FromMap {
        what,
        value: PhantomData,
    })
}

/// Reads the value of an optional field that is there. An optional field
/// is left out when it has nothing to say; on its own, an `Option` would
/// also read `null` as `None`.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use guchopa_core::{Grid, Hand, Signs};
    use guchopa_solver::logic::{Action, Exclusion, Reason, Step};
    use serde_json::{Value, json};

    use super::*;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// Reads a request to generate from JSON.
    fn request(value: Value) -> Result<GenerateRequest, String> {
        GenerateRequest::deserialize(value).map_err(|error| error.to_string())
    }

    /// A request to generate with the given seed, as JSON.
    fn with_seed(seed: &str) -> Value {
        json!({ "rules": { "hands": 2 }, "size": 6, "seed": seed })
    }

    /// Serves a request to generate that is given as JSON.
    fn served(value: Value) -> Result<Value, EngineError> {
        serve_generate(value, serde_json::value::Serializer)
    }

    /// The puzzle of the seed 1 at size 6 with its solution.
    fn example() -> GenerateResult {
        let request = request(with_seed("1")).unwrap();
        generate(&request).unwrap()
    }

    #[test]
    fn a_request_to_generate_is_read_with_its_defaults() {
        assert_eq!(
            request(with_seed("1")),
            Ok(GenerateRequest {
                rules: TWO,
                size: 6,
                seed: 1,
                difficulty: None,
                style: Style::Mixed,
            })
        );
        let full = json!({
            "rules": { "hands": 3 },
            "size": 9,
            "seed": "18446744073709551615",
            "difficulty": "master",
            "style": "sign-heavy",
        });
        assert_eq!(
            request(full),
            Ok(GenerateRequest {
                rules: Rules {
                    hands: Hands::Three
                },
                size: 9,
                seed: u64::MAX,
                difficulty: Some(Difficulty::Master),
                style: Style::SignHeavy,
            })
        );
    }

    #[test]
    fn a_seed_is_a_decimal_number_and_nothing_else() {
        for (text, seed) in [
            ("0", 0),
            ("7", 7),
            ("10", 10),
            ("18446744073709551615", u64::MAX),
        ] {
            assert_eq!(parse_seed(text), Some(seed), "{text:?}");
            assert_eq!(request(with_seed(text)).unwrap().seed, seed);
        }
        for text in [
            "",
            " ",
            "+1",
            "-1",
            "-0",
            " 1",
            "1 ",
            "1\n",
            "01",
            "00",
            "1.0",
            "1e3",
            "0x10",
            "1_000",
            "one",
            "١",
            "18446744073709551616",
            "99999999999999999999",
            "100000000000000000000000000000000000000",
        ] {
            assert_eq!(parse_seed(text), None, "{text:?}");
            let error = request(with_seed(text)).unwrap_err();
            assert!(error.contains("is not a whole number from 0 to"), "{error}");
        }
        // The seed is text: a number is refused whatever its value.
        for seed in [json!(1), json!(1.5), json!(null), json!(["1"])] {
            let value = json!({ "rules": { "hands": 2 }, "size": 6, "seed": seed });
            let error = request(value).unwrap_err();
            assert!(error.contains("expected a string"), "{error}");
        }
    }

    #[test]
    fn a_request_is_a_map_of_exactly_its_fields() {
        let cases = [
            // A list of the field values.
            (json!([{ "hands": 2 }, 6, "1"]), "expected a map"),
            (json!("generate"), "expected a map"),
            (json!(null), "expected a map"),
            // Missing fields.
            (json!({}), "missing field `rules`"),
            (
                json!({ "rules": { "hands": 2 }, "seed": "1" }),
                "missing field `size`",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 6 }),
                "missing field `seed`",
            ),
            // Fields of another type or with a value that does not exist.
            (
                json!({ "rules": 2, "size": 6, "seed": "1" }),
                "expected a map",
            ),
            (
                json!({ "rules": { "hands": 4 }, "size": 6, "seed": "1" }),
                "2 or 3",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": "6", "seed": "1" }),
                "expected u8",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 256, "seed": "1" }),
                "expected u8",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": -6, "seed": "1" }),
                "expected u8",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 6.5, "seed": "1" }),
                "expected u8",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 6, "seed": "1", "difficulty": "any" }),
                "`any` is not the name of a tier",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 6, "seed": "1", "style": "easy" }),
                "unknown variant `easy`",
            ),
            // An optional field is left out, not null.
            (
                json!({ "rules": { "hands": 2 }, "size": 6, "seed": "1", "difficulty": null }),
                "expected",
            ),
            (
                json!({ "rules": { "hands": 2 }, "size": 6, "seed": "1", "style": null }),
                "expected",
            ),
            // Unknown fields, among them a misspelt one.
            (
                json!({ "rules": { "hands": 2 }, "size": 6, "seed": "1", "dificulty": "easy" }),
                "unknown field `dificulty`",
            ),
            (
                json!({ "rules": { "hands": 2, "uniqueLines": true }, "size": 6, "seed": "1" }),
                "unknown field `uniqueLines`",
            ),
        ];
        for (value, expected) in cases {
            let error = request(value.clone()).unwrap_err();
            assert!(error.contains(expected), "{value}: {error}");
            // Whatever is wrong with it, a request that cannot be read is
            // an invalid request.
            let error = served(value.clone()).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest, "{value}");
            assert!(error.message.contains(expected), "{value}: {error}");
        }
    }

    #[test]
    fn generate_answers_with_the_puzzle_of_the_generator() {
        let request = GenerateRequest {
            rules: TWO,
            size: 6,
            seed: 1,
            difficulty: Some(Difficulty::Hard),
            style: Style::SignHeavy,
        };
        let params = GeneratorParams {
            rules: TWO,
            size: 6,
            style: Style::SignHeavy,
            difficulty: Some(Difficulty::Hard),
        };
        let generated = generate_seeded(1, &params).unwrap();
        assert_eq!(
            generate(&request),
            Ok(GenerateResult {
                puzzle: generated.puzzle,
                solution: generated.solution,
                difficulty: Difficulty::Hard,
                seed: 1,
                style: Style::SignHeavy,
                stats: generated.stats,
                generator_version: GENERATOR_VERSION,
            })
        );
    }

    #[test]
    fn the_answer_of_generate_has_the_fields_of_the_contract() {
        let mut value = with_seed("18446744073709551615");
        value["size"] = json!(4);
        let answer = served(value).unwrap();
        let Value::Object(fields) = &answer else {
            panic!("the answer is a map: {answer}");
        };
        let mut names: Vec<&str> = fields.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "difficulty",
                "generatorVersion",
                "puzzle",
                "seed",
                "solution",
                "stats",
                "style",
            ]
        );
        // The seed is text again, and the style is named although the
        // request left it out.
        assert_eq!(answer["seed"], json!("18446744073709551615"));
        assert_eq!(answer["style"], json!("mixed"));
        assert_eq!(answer["generatorVersion"], json!(GENERATOR_VERSION));
        assert_eq!(answer["puzzle"]["size"], json!(4));
        assert_eq!(answer["solution"].as_array().map(Vec::len), Some(4));
        assert!(answer["difficulty"].is_string());
        let stats = answer["stats"].as_object().expect("a map");
        assert_eq!(stats.len(), 3);
        assert_eq!(stats["attempts"], json!(1));
    }

    #[test]
    fn generate_tells_a_size_of_no_game_from_one_that_is_not_offered() {
        let code = |rules: u8, size: u8| {
            let value = json!({ "rules": { "hands": rules }, "size": size, "seed": "1" });
            served(value).map_err(|error| error.code)
        };
        // Sizes that the rules do not allow.
        for (rules, size) in [(2, 0), (2, 2), (2, 5), (2, 18), (3, 4), (3, 8), (3, 15)] {
            assert_eq!(
                code(rules, size).unwrap_err(),
                ErrorCode::InvalidRequest,
                "{size}"
            );
        }
        // Sizes that they allow and that the generator does not offer.
        for (rules, size) in [(2, 14), (2, 16), (3, 12)] {
            assert_eq!(
                code(rules, size).unwrap_err(),
                ErrorCode::Unsupported,
                "{size}"
            );
        }
        assert!(code(2, 4).is_ok());
        assert!(code(2, 10).is_ok());
        assert!(code(3, 6).is_ok());

        // A difficulty that the size and the style do not reach.
        let mut value = with_seed("1");
        value["style"] = json!("classic");
        value["difficulty"] = json!("master");
        let error = served(value).unwrap_err();
        assert_eq!(error.code, ErrorCode::Unsupported);
        assert_eq!(
            error.message,
            "puzzles of size 6 with 2 hands in the style classic and of the difficulty master \
             are not offered"
        );
    }

    #[test]
    fn generate_refuses_everything_that_info_does_not_list() {
        let mut listed = Vec::new();
        for game in info().games {
            for size in &game.sizes {
                for entry in &size.styles {
                    let any = [None].into_iter();
                    for difficulty in any.chain(entry.difficulties.iter().copied().map(Some)) {
                        listed.push((game.rules, size.size, entry.style, difficulty));
                    }
                }
            }
        }
        let mut refused = 0;
        for rules in [TWO, THREE] {
            for &size in rules.sizes() {
                for style in Style::ALL {
                    for difficulty in Difficulty::ALL.map(Some).into_iter().chain([None]) {
                        if listed.contains(&(rules, size, style, difficulty)) {
                            continue;
                        }
                        let request = GenerateRequest {
                            rules,
                            size,
                            seed: 1,
                            difficulty,
                            style,
                        };
                        let error = generate(&request).unwrap_err();
                        assert_eq!(error.code, ErrorCode::Unsupported, "{request:?}");
                        refused += 1;
                    }
                }
            }
        }
        // Seven sizes of one game and three of the other, each in three styles
        // with five difficulties and without one.
        assert_eq!(refused + listed.len(), (7 + 3) * 3 * 6);
    }

    #[test]
    fn generate_makes_a_three_hand_puzzle_of_every_difficulty_that_it_lists() {
        let game = info().games.pop().expect("a game");
        assert_eq!(game.rules, THREE);
        let size = &game.sizes[0];
        assert_eq!(size.size, 6);
        for StyleInfo {
            style,
            difficulties,
        } in &size.styles
        {
            for difficulty in difficulties.iter().copied().map(Some).chain([None]) {
                let request = GenerateRequest {
                    rules: THREE,
                    size: 6,
                    seed: 7,
                    difficulty,
                    style: *style,
                };
                let result = generate(&request).unwrap();
                assert_eq!(result.puzzle.rules(), THREE, "{request:?}");
                assert_eq!(result.puzzle.size(), 6, "{request:?}");
                assert!(result.solution.satisfies(&result.puzzle), "{request:?}");
                assert_eq!(result.style, *style, "{request:?}");
                match difficulty {
                    Some(difficulty) => assert_eq!(result.difficulty, difficulty, "{request:?}"),
                    // The last of the list is the cap of a puzzle without a
                    // difficulty.
                    None => assert!(Some(&result.difficulty) <= difficulties.last()),
                }
            }
        }
    }

    /// The request for a hint on `board`, a board of the example puzzle.
    fn hint_on(puzzle: &Puzzle, cells: Grid) -> Result<Hint, EngineError> {
        hint(&HintRequest {
            puzzle: puzzle.clone(),
            board: Board::new(cells),
        })
    }

    #[test]
    fn hint_answers_like_the_solver() {
        let GenerateResult {
            puzzle, solution, ..
        } = example();
        let solver = LogicSolver::default();
        let start = Board::new(puzzle.givens().clone());
        let first = hint_on(&puzzle, puzzle.givens().clone()).unwrap();
        assert!(matches!(first, Hint::Step(_)));
        assert_eq!(Ok(first), solver.hint(&puzzle, &start));
        assert_eq!(hint_on(&puzzle, solution.to_grid()), Ok(Hint::Solved));

        let mut wrong = solution.to_grid();
        let cell = Cell::new(0, 0);
        let other = match solution.get(cell) {
            Hand::Rock => Hand::Paper,
            _ => Hand::Rock,
        };
        wrong.set(cell, Some(other));
        assert_eq!(
            hint_on(&puzzle, wrong),
            Ok(Hint::Mistakes { cells: vec![cell] })
        );
    }

    #[test]
    fn hint_refuses_a_board_that_is_not_one_of_the_puzzle() {
        let puzzle = example().puzzle;
        let invalid = |result: Result<Hint, EngineError>| {
            let error = result.unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest);
            error.message
        };

        // Another size.
        assert_eq!(
            invalid(hint_on(&puzzle, Grid::new(4))),
            "the board has 4 rows and columns, but the puzzle has 6"
        );
        // A given that is missing or changed.
        let (given, hand) = puzzle.givens().filled().next().expect("a given");
        let mut cells = puzzle.givens().clone();
        cells.set(given, None);
        let message = invalid(hint_on(&puzzle, cells.clone()));
        assert!(
            message.starts_with("the board does not hold the given hand"),
            "{message}"
        );
        let other = if hand == Hand::Rock {
            Hand::Paper
        } else {
            Hand::Rock
        };
        cells.set(given, Some(other));
        invalid(hint_on(&puzzle, cells));
        // A hand of the other game, in a cell or in a note. The solver
        // alone would call the first a mistake and not look at the second.
        let mut cells = puzzle.givens().clone();
        let empty = Cell::all(6)
            .find(|&cell| cells.get(cell).is_none())
            .expect("an empty cell");
        cells.set(empty, Some(Hand::Scissors));
        let message = invalid(hint_on(&puzzle, cells));
        assert!(
            message.starts_with(
                "the board holds a hand that the game with 2 hands does not have, in row "
            ),
            "{message}"
        );
        let mut board = Board::new(puzzle.givens().clone());
        board.set_note(empty, HandSet::only(Hand::Scissors));
        let request = HintRequest {
            puzzle: puzzle.clone(),
            board,
        };
        invalid(hint(&request));

        // Notes of the game are fine, and they change nothing.
        let mut board = Board::new(puzzle.givens().clone());
        board.set_note(empty, HandSet::full(Hands::Two));
        let request = HintRequest {
            puzzle: puzzle.clone(),
            board,
        };
        assert_eq!(hint(&request), hint_on(&puzzle, puzzle.givens().clone()));
    }

    /// Solves a puzzle.
    fn solve_puzzle(puzzle: &Puzzle) -> Result<Solution, EngineError> {
        solve(&SolveRequest {
            puzzle: puzzle.clone(),
        })
    }

    #[test]
    fn hint_and_solve_say_what_is_wrong_with_a_puzzle() {
        let GenerateResult {
            puzzle, solution, ..
        } = example();
        let code = |puzzle: &Puzzle| {
            let result = hint_on(puzzle, puzzle.givens().clone());
            assert_eq!(result.as_ref().err(), solve_puzzle(puzzle).as_ref().err());
            result.map_err(|error| (error.code, error.message))
        };

        // Without a given the puzzle has more solutions.
        let mut open = puzzle.clone();
        let (given, hand) = puzzle.givens().filled().next().expect("a given");
        open.remove_given(given);
        assert_eq!(
            code(&open),
            Err((
                ErrorCode::NotUnique,
                String::from("the puzzle has more than one solution")
            ))
        );
        // With a given that the solution does not have it has none.
        let mut broken = puzzle.clone();
        let (cell, right) = solution
            .iter()
            .find(|&(cell, _)| puzzle.givens().get(cell).is_none())
            .expect("an empty cell");
        let wrong = if right == Hand::Rock {
            Hand::Paper
        } else {
            Hand::Rock
        };
        broken.set_given(cell, Some(wrong)).unwrap();
        assert_eq!(
            code(&broken),
            Err((
                ErrorCode::NoSolution,
                String::from("the puzzle has no solution")
            ))
        );
        assert_eq!(hand, solution.get(given));
    }

    /// A three-hand puzzle of size 6 with its solution.
    fn three_hand_example(difficulty: Difficulty) -> GenerateResult {
        let request = GenerateRequest {
            rules: THREE,
            size: 6,
            seed: 1,
            difficulty: Some(difficulty),
            style: Style::SignHeavy,
        };
        generate(&request).unwrap()
    }

    /// A three-hand puzzle without a clue.
    fn blank(size: u8) -> Puzzle {
        Puzzle::new(THREE, Grid::new(size), Signs::new(size)).unwrap()
    }

    /// Does with a board what a page does with a step that its player
    /// accepts: a hand goes into the cell, and a hand that is out leaves the
    /// note, which holds the two others when it had none.
    fn accept(board: &mut Board, step: &Step) {
        for action in &step.actions {
            match *action {
                Action::Place { cell, hand } => board.set(cell, Some(hand)),
                Action::Eliminate { cell, hand } => {
                    let mut note = board.note(cell);
                    note.remove(hand);
                    if note.is_empty() {
                        note = HandSet::full(Hands::Three);
                        note.remove(hand);
                    }
                    board.set_note(cell, note);
                }
            }
        }
    }

    #[test]
    fn hint_leads_through_a_three_hand_puzzle_by_the_steps_of_its_rating() {
        let GenerateResult {
            puzzle,
            solution,
            difficulty,
            ..
        } = three_hand_example(Difficulty::Master);
        let rating = LogicSolver::default().solve_with_difficulty(&puzzle);
        let rating = rating.unwrap();
        assert_eq!(rating.difficulty, Some(difficulty));
        let mut board = Board::new(puzzle.givens().clone());
        let mut noted = false;
        for expected in rating.steps {
            let answer = hint(&HintRequest {
                puzzle: puzzle.clone(),
                board: board.clone(),
            });
            if let Ok(Hint::Step(Step {
                reason: Reason::LastHand { excluded, .. },
                ..
            })) = &answer
            {
                noted |= excluded.iter().any(|out| out.why == Exclusion::Noted);
            }
            accept(&mut board, &expected);
            assert_eq!(answer, Ok(Hint::Step(expected)));
        }
        // The notes of the board have a part in the hints of this game.
        assert!(noted);
        assert_eq!(board.cells(), &solution.to_grid());
        assert_eq!(hint(&HintRequest { puzzle, board }), Ok(Hint::Solved));
    }

    #[test]
    fn hint_and_solve_serve_every_size_of_the_three_hand_game() {
        let code = |result: Result<(), EngineError>| result.unwrap_err().code;
        for &size in THREE.sizes() {
            // The puzzle without a clue has more than one solution, which is
            // another answer than that the size is not offered.
            let puzzle = blank(size);
            let answer = hint_on(&puzzle, Grid::new(size));
            assert_eq!(code(answer.map(drop)), ErrorCode::NotUnique, "{size}");
            let answer = solve_puzzle(&puzzle);
            assert_eq!(code(answer.map(drop)), ErrorCode::NotUnique, "{size}");
        }
    }

    #[test]
    fn hint_refuses_a_three_hand_board_before_it_solves_the_puzzle() {
        // The puzzle has more than one solution, but the board comes first.
        let puzzle = blank(6);
        let error = hint_on(&puzzle, Grid::new(9)).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidRequest);
        // Scissors are a hand of this game, in a cell and in a note.
        let mut board = Board::new(Grid::new(6));
        board.set(Cell::new(0, 0), Some(Hand::Scissors));
        board.set_note(Cell::new(0, 1), HandSet::full(Hands::Three));
        let request = HintRequest { puzzle, board };
        assert_eq!(hint(&request).unwrap_err().code, ErrorCode::NotUnique);

        // Notes that do not fit the board are no board at all.
        let puzzle = serde_json::to_value(&request.puzzle).unwrap();
        let cells = &puzzle["givens"];
        let empty = json!([[], [], [], [], [], []]);
        let full = json!([empty, empty, empty, empty, empty, empty]);
        let mut unknown = full.clone();
        unknown[2][3] = json!([1, 3]);
        let cases = [
            (json!([empty]), "notes: expected 6 rows, found 1"),
            (json!([[], [], [], [], [], []]), "notes: expected 6 entries"),
            (json!([empty, null]), "expected a sequence"),
            (unknown, "3"),
        ];
        for (notes, expected) in cases {
            let board = json!({ "cells": cells, "notes": notes });
            let request = json!({ "puzzle": puzzle, "board": board });
            let error = serve_hint(request, serde_json::value::Serializer).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest, "{notes}");
            assert!(error.message.contains(expected), "{notes}: {error}");
        }
    }

    #[test]
    fn solve_finds_the_solution_that_the_generator_returns() {
        for (size, seed) in [(4, "0"), (6, "1"), (8, "2"), (10, "3"), (12, "4")] {
            let mut value = with_seed(seed);
            value["size"] = json!(size);
            let result = generate(&request(value).unwrap()).unwrap();
            assert_eq!(solve_puzzle(&result.puzzle), Ok(result.solution));
        }
        let result = three_hand_example(Difficulty::Medium);
        assert_eq!(solve_puzzle(&result.puzzle), Ok(result.solution));
    }

    #[test]
    fn a_request_to_solve_is_a_map_of_a_puzzle() {
        let answer = served(with_seed("1")).unwrap();
        let puzzle = &answer["puzzle"];
        let served = |value: Value| serve_solve(value, serde_json::value::Serializer);
        // The solution has the form that it has next to a new puzzle.
        assert_eq!(
            served(json!({ "puzzle": puzzle })),
            Ok(answer["solution"].clone())
        );

        let cases = [
            (json!([puzzle]), "expected a map"),
            (json!({}), "missing field `puzzle`"),
            // The puzzle itself in the place of the request.
            (puzzle.clone(), "unknown field `givens`"),
            (
                json!({ "puzzle": puzzle, "board": { "cells": puzzle["givens"] } }),
                "unknown field `board`",
            ),
        ];
        for (value, expected) in cases {
            let error = served(value.clone()).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest, "{value}");
            assert!(error.message.contains(expected), "{value}: {error}");
        }
    }

    #[test]
    fn a_request_for_a_hint_is_a_map_of_a_puzzle_and_a_board() {
        let puzzle = serde_json::to_value(example().puzzle).unwrap();
        let board = json!({ "cells": puzzle["givens"] });
        let served = |value: Value| serve_hint(value, serde_json::value::Serializer);
        let answer = served(json!({ "puzzle": puzzle, "board": board })).unwrap();
        assert_eq!(answer["kind"], json!("step"));

        let mut small = puzzle.clone();
        small["size"] = json!(4);
        let mut odd = puzzle.clone();
        odd["rules"] = json!({ "hands": 3 });
        odd["size"] = json!(6);
        let cases = [
            (json!([puzzle, board]), "expected a map"),
            (json!({ "puzzle": puzzle }), "missing field `board`"),
            (json!({ "board": board }), "missing field `puzzle`"),
            (
                json!({ "puzzle": puzzle, "board": board, "notes": [] }),
                "unknown field `notes`",
            ),
            (
                json!({ "puzzle": puzzle, "board": puzzle["givens"] }),
                "expected a map",
            ),
            (
                json!({ "puzzle": puzzle, "board": { "cells": puzzle["givens"], "notes": null } }),
                "expected",
            ),
            // A puzzle that is none: its size is not the size of its
            // givens.
            (
                json!({ "puzzle": small, "board": board }),
                "the size is 4 but the givens have 6 rows",
            ),
        ];
        for (value, expected) in cases {
            let error = served(value.clone()).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest, "{value}");
            assert!(error.message.contains(expected), "{value}: {error}");
        }
        // The same puzzle under the rules of the other game is a puzzle, but
        // its clues do not lead to one solution there.
        let error = served(json!({ "puzzle": odd, "board": board })).unwrap_err();
        assert_eq!(error.code, ErrorCode::NotUnique);
    }

    #[test]
    fn info_lists_the_ladders_and_the_capability_table() {
        let info = info();
        assert_eq!(info.engine_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.generator_version, GENERATOR_VERSION);
        let ladder: Vec<Technique> = info.techniques.iter().map(|rung| rung.technique).collect();
        assert_eq!(ladder, Technique::LADDER);
        for rung in &info.techniques {
            assert_eq!(rung.difficulty, rung.technique.difficulty());
        }
        let tiers: Vec<Difficulty> = info.techniques.iter().map(|rung| rung.difficulty).collect();
        assert!(tiers.is_sorted());

        // Flattened again, the games are the table.
        let mut entries = Vec::new();
        for game in &info.games {
            assert!(!game.sizes.is_empty());
            for size in &game.sizes {
                assert!(!size.styles.is_empty());
                for style in &size.styles {
                    entries.push((game.rules, size.size, style.style, &style.difficulties[..]));
                }
            }
        }
        let table: Vec<_> = capabilities()
            .iter()
            .map(|entry| (entry.rules, entry.size, entry.style, entry.difficulties))
            .collect();
        assert_eq!(entries, table);

        // The two-hand game comes first, and its ladder is the one above.
        let [two, three] = &info.games[..] else {
            panic!("there are two games");
        };
        let sizes = |game: &GameInfo| -> Vec<u8> { game.sizes.iter().map(|s| s.size).collect() };
        assert_eq!(two.rules, TWO);
        assert_eq!(sizes(two), [4, 6, 8, 10, 12]);
        assert_eq!(two.techniques, None);
        // The three-hand game brings its own.
        assert_eq!(three.rules, THREE);
        assert_eq!(sizes(three), [6, 9]);
        let rungs = three.techniques.as_ref().expect("the ladder of the game");
        let names: Vec<Technique> = rungs.iter().map(|rung| rung.technique).collect();
        assert_eq!(names, Technique::THREE_HAND_LADDER);
        assert!(rungs.is_sorted_by_key(|rung| rung.difficulty));
        assert_eq!(rungs[10].difficulty, Difficulty::Expert);
        assert_eq!(rungs[12].difficulty, Difficulty::Master);
    }

    #[test]
    fn a_table_with_several_games_is_grouped_by_game_and_size() {
        use Difficulty::{Easy, Medium};

        let entry = |rules, size, style, difficulties| Capability {
            rules,
            size,
            style,
            difficulties,
        };
        let table = [
            entry(TWO, 4, Style::Mixed, &[Easy][..]),
            entry(TWO, 4, Style::Classic, &[Easy, Medium][..]),
            entry(TWO, 6, Style::SignHeavy, &[Medium][..]),
            entry(THREE, 6, Style::Mixed, &[Easy][..]),
        ];
        let mut games = serde_json::to_value(games(&table)).unwrap();
        // The ladder comes with the game, whatever the table lists for it.
        let ladder = games[1].as_object_mut().unwrap().remove("techniques");
        assert_eq!(ladder.unwrap().as_array().map(Vec::len), Some(13));
        assert_eq!(
            games,
            json!([
                {
                    "rules": { "hands": 2 },
                    "sizes": [
                        {
                            "size": 4,
                            "styles": [
                                { "style": "mixed", "difficulties": ["easy"] },
                                { "style": "classic", "difficulties": ["easy", "medium"] },
                            ],
                        },
                        {
                            "size": 6,
                            "styles": [{ "style": "sign-heavy", "difficulties": ["medium"] }],
                        },
                    ],
                },
                {
                    "rules": { "hands": 3 },
                    "sizes": [{
                        "size": 6,
                        "styles": [{ "style": "mixed", "difficulties": ["easy"] }],
                    }],
                },
            ])
        );
    }

    #[test]
    fn info_is_written_in_the_shape_of_the_contract() {
        let info = serve_info(serde_json::value::Serializer).unwrap();
        let Value::Object(fields) = &info else {
            panic!("the answer is a map: {info}");
        };
        let mut names: Vec<&str> = fields.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["engineVersion", "games", "generatorVersion", "techniques"]
        );
        assert_eq!(info["engineVersion"], json!(env!("CARGO_PKG_VERSION")));
        assert_eq!(
            info["techniques"][0],
            json!({ "technique": "pair", "difficulty": "easy" })
        );
        assert_eq!(
            info["techniques"][8],
            json!({ "technique": "last-pair", "difficulty": "medium" })
        );
        assert_eq!(
            info["techniques"][9],
            json!({ "technique": "group-count", "difficulty": "hard" })
        );
        assert_eq!(
            info["techniques"][12],
            json!({ "technique": "rectangle", "difficulty": "expert" })
        );
        assert_eq!(
            info["techniques"][14],
            json!({ "technique": "what-if-long", "difficulty": "master" })
        );
        assert_eq!(info["techniques"].as_array().map(Vec::len), Some(15));
        assert_eq!(info["games"][0]["rules"], json!({ "hands": 2 }));
        assert_eq!(
            info["games"][0]["sizes"][0]["styles"][2],
            json!({ "style": "classic", "difficulties": ["easy"] })
        );
        // The ladder of the two-hand game is left out of the game, not null.
        assert_eq!(info["games"][0].get("techniques"), None);
        let three = &info["games"][1];
        assert_eq!(three["rules"], json!({ "hands": 3 }));
        assert_eq!(
            three["sizes"][1]["styles"][2],
            json!({ "style": "classic", "difficulties": ["easy", "hard", "master"] })
        );
        assert_eq!(
            three["techniques"][3],
            json!({ "technique": "linked-last-hand", "difficulty": "medium" })
        );
        assert_eq!(
            three["techniques"][10],
            json!({ "technique": "long-line-fit", "difficulty": "expert" })
        );
        assert_eq!(
            three["techniques"][12],
            json!({ "technique": "what-if-long", "difficulty": "master" })
        );
    }

    #[test]
    fn an_error_is_written_as_its_code_and_its_message() {
        let names = ErrorCode::ALL.map(ErrorCode::name);
        assert_eq!(
            names,
            [
                "invalid-request",
                "unsupported",
                "target-not-reached",
                "no-solution",
                "not-unique",
                "internal",
            ]
        );
        for code in ErrorCode::ALL {
            let error = EngineError::new(code, "what went wrong");
            assert_eq!(
                serde_json::to_value(&error).unwrap(),
                json!({ "code": code.name(), "message": "what went wrong" })
            );
            assert_eq!(error.to_string(), "what went wrong");
        }
    }

    #[test]
    fn an_answer_that_cannot_be_written_is_an_internal_error() {
        // A writer that refuses everything.
        let mut sink = [0_u8; 0];
        let mut serializer = serde_json::Serializer::new(&mut sink[..]);
        let error = serve_info(&mut serializer).unwrap_err();
        assert_eq!(error.code, ErrorCode::Internal);
    }
}

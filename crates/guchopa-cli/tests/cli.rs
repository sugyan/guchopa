//! Runs the `guchopa` program and checks what it prints and how it exits.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use guchopa_core::{Grid, Puzzle, Solution};
use guchopa_generator::GENERATOR_VERSION;
use serde_json::{Value, json};

/// The puzzle of `generate --size 6 --seed 1`.
const SEED_1: &str = "\
+-------------+
| . . . . . . |
|             |
| . R . . . . |
|             |
| P . . . .=. |
|             |
| . . . R R . |
|             |
| P . . . . . |
|     =       |
| . R . . P . |
+-------------+
";

/// The solution of [`SEED_1`].
const SEED_1_SOLUTION: &str = "\
+-------------+
| R P P R R P |
|             |
| R R P R P P |
|             |
| P P R P R R |
|             |
| R P P R R P |
|             |
| P R R P P R |
|             |
| P R R P P R |
+-------------+
";

/// A board of size 4 without a clue, which has 90 solutions.
const BLANK: &str = "\
+---------+
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
";

/// A puzzle whose first row asks for three rocks.
const IMPOSSIBLE: &str = "\
+---------+
| R=.=. . |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
";

/// A puzzle with one solution, rated expert: what three lines say of two cells
/// of a fourth one is needed once.
const EXPERT: &str = "\
+-------------+
| P .=. . . . |
|             |
| . . . . . . |
|         =   |
| . . .x. .x. |
|             |
| .=. . . . . |
|             |
| . . . .=. . |
|             |
| P . . . . . |
+-------------+
";

/// A puzzle of the three-hand game with one solution.
const THREE_HANDS: &str = "\
hands=3
+-------------+
| . . .=. . . |
|     ^       |
| . . . . . . |
|       ^   = |
| . . . S . . |
|       v     |
| . . . .=. S |
| =           |
| . R . . . . |
|             |
| R>. . . S . |
+-------------+
";

/// The solution of [`THREE_HANDS`].
const THREE_HANDS_SOLUTION: &str = "\
hands=3
+-------------+
| R P S S R P |
|             |
| P S R P S R |
|             |
| P P S S R R |
|             |
| S R R P P S |
|             |
| S R P R P S |
|             |
| R S P R S P |
+-------------+
";

/// A puzzle of the three-hand game with one solution, rated hard. The logic
/// solver rules hands out on its way.
const THREE_HANDS_NOTES: &str = "\
hands=3
+-------------+
| . . . .<.=. |
|             |
| . S . . . P |
|     ^       |
| R .>. . . . |
|       ^     |
| . R . . . . |
|             |
| R . . . . . |
|             |
| P S . .>R . |
+-------------+
";

/// A puzzle of the three-hand game with one solution, rated expert: one of its
/// lines has more ways to be completed than a hard puzzle asks for.
const THREE_HANDS_EXPERT: &str = "\
hands=3
+-------------+
| .=. . . . . |
|             |
| P . . R . . |
|     ^       |
| . . . . S . |
|   v     =   |
| P S . . . . |
|     =       |
| . . . . . . |
|       v     |
| R . . . . . |
+-------------+
";

/// A puzzle of the three-hand game with one solution whose first step rules a
/// hand out, and whose second step rests on that.
const THREE_HANDS_NOTED: &str = "\
hands=3
+-------------+
| . . . S=S . |
|             |
| . . P . . . |
|             |
| . . . . . . |
|   v     ^   |
| . . . . .<. |
|     ^ ^ ^ v |
| .=. . . . . |
| v           |
| . . . . R=R |
+-------------+
";

/// The notes of a board of six without a note.
const NO_NOTES: &str = "\
. . . . . .
. . . . . .
. . . . . .
. . . . . .
. . . . . .
. . . . . .
";

/// A puzzle of the three-hand game with one solution on which the logic
/// solver rules hands out and then finds nothing more.
const THREE_HANDS_UNRATED: &str = "\
hands=3
+-------------+
| .<. . . . . |
|   ^         |
| . . . . . . |
|     ^       |
| .<. . . R . |
|   ^   v   ^ |
| . . .>.<. . |
| ^     =     |
| . . . . .>. |
| ^           |
| . . .=. . . |
+-------------+
";

/// A puzzle with one solution, rated master: its first two steps are what-ifs
/// with long chains.
const LONG_WHAT_IFS: &str = "\
+-------------+
| . . . .=. . |
|             |
| . . . .x. . |
|             |
| . . . . . . |
|     =       |
| . .x. R . . |
|   =         |
| . . . . . . |
| =           |
| . . . . . . |
+-------------+
";

/// A puzzle with one solution that is beyond the techniques: the logic
/// solver finds one step on it and then no other.
const UNRATED: &str = "\
+-------------+
| .x. . . . . |
|         x = |
| . . . . . . |
| x           |
| . . . . P . |
|   =         |
| . . . . . . |
|             |
| . . . . . . |
|             |
| .=. .=. . . |
+-------------+
";

/// A puzzle with one solution on which the logic solver finds no step.
const STUCK: &str = "\
+-------------+
| . . .=. . . |
|             |
| . . . . .x. |
|     x       |
| . .=. . . . |
|             |
| . R . . . . |
|     x     = |
| . . . .x.x. |
|             |
| . .x.x. . . |
+-------------+
";

/// The puzzle of `generate --hands 3 --size 6 --seed 1`.
const THREE_HAND_SEED_1: &str = "\
hands=3
+-------------+
| . .<. .>.<. |
|   =     ^   |
| . . . P . . |
|             |
| . S .<. . . |
|             |
| R . .<. . . |
|   =         |
| . . . . P . |
|         ^ = |
| P . . . . . |
+-------------+
";

/// What a run of the program gave.
struct Run {
    /// The exit code.
    code: i32,
    stdout: String,
    stderr: String,
}

/// Runs the program with `args` and with `input` on its standard input.
fn run_with_input(args: &[&str], input: &str) -> Run {
    let mut child = Command::new(env!("CARGO_BIN_EXE_guchopa"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // The inputs are far smaller than the buffer of a pipe, so the write
    // does not wait for the program. A program that does not read its
    // input may have closed the pipe already, which is not a failure.
    let mut stdin = child.stdin.take().expect("standard input is a pipe");
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().expect("the program ends");
    Run {
        code: status.code().expect("the program exits by itself"),
        stdout: String::from_utf8(stdout).expect("the output is text"),
        stderr: String::from_utf8(stderr).expect("the messages are text"),
    }
}

/// Runs the program with `args` and nothing on its standard input.
fn run(args: &[&str]) -> Run {
    run_with_input(args, "")
}

/// Runs the program, expects it to succeed without a message and returns
/// what it printed.
fn output(args: &[&str], input: &str) -> String {
    let run = run_with_input(args, input);
    assert_eq!(run.stderr, "", "{args:?}");
    assert_eq!(run.code, 0, "{args:?}");
    run.stdout
}

/// Runs `generate` with `args` for a puzzle in the text format, expects it
/// to succeed and returns the puzzle and its rating, which is the one
/// message of such a run.
fn generated(args: &[&str]) -> (String, String) {
    let run = run(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    let rating = run
        .stderr
        .strip_prefix("difficulty: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("a line with the rating: {:?}", run.stderr));
    (run.stdout, rating.to_owned())
}

/// Runs the program, expects it to fail with the exit code 1 and without
/// output, and returns its message.
fn failure(args: &[&str], input: &str) -> String {
    let run = run_with_input(args, input);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(run.code, 1, "{args:?}: {}", run.stderr);
    run.stderr
}

/// Writes `text` to a file for one test and returns its path.
fn file(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).expect("the file can be written");
    path
}

#[test]
fn generate_prints_the_puzzle_of_a_seed() {
    let args = ["generate", "--size", "6", "--seed", "1"];
    let expected = (SEED_1.to_owned(), String::from("medium"));
    assert_eq!(generated(&args), expected);
    // The default style and format, spelled out.
    let args = [
        "generate", "--size", "6", "--seed", "1", "--style", "mixed", "--format", "text",
    ];
    assert_eq!(generated(&args), expected);
}

#[test]
fn generate_makes_a_puzzle_of_the_difficulty_that_is_asked_for() {
    let cases = [
        ("4", "sign-heavy", "expert"),
        ("6", "sign-heavy", "master"),
        ("6", "mixed", "easy"),
        ("6", "classic", "medium"),
        ("6", "mixed", "hard"),
        ("8", "mixed", "expert"),
    ];
    for (size, style, difficulty) in cases {
        let args = [
            "generate",
            "--size",
            size,
            "--seed",
            "1",
            "--style",
            style,
            "--difficulty",
            difficulty,
        ];
        let (puzzle, rating) = generated(&args);
        assert_eq!(rating, difficulty, "{args:?}");
        // The other commands agree: the rating is the one of `rate`.
        let report = output(&["rate"], &puzzle);
        let first = report.lines().next().expect("a first line");
        assert_eq!(first, format!("difficulty: {difficulty}"), "{args:?}");
        assert_eq!(output(&["solve", "--count", "2"], &puzzle), "1\n");

        // The JSON names the rating and the attempts.
        let json = output(&[&args[..], &["--format", "json"]].concat(), "");
        let value: Value = serde_json::from_str(&json).expect("the output is JSON");
        assert_eq!(value["difficulty"], json!(difficulty));
        assert!(value["stats"]["attempts"].as_u64() >= Some(1));
        let same: Puzzle = serde_json::from_value(value["puzzle"].clone()).expect("a puzzle");
        assert_eq!(format!("{same}\n"), puzzle);
    }
    // The seed 1 needs three attempts for a hard puzzle of size 6.
    let args = [
        "generate",
        "--size",
        "6",
        "--seed",
        "1",
        "--difficulty",
        "hard",
        "--format",
        "json",
    ];
    let value: Value = serde_json::from_str(&output(&args, "")).expect("the output is JSON");
    assert_eq!(
        value["stats"],
        json!({ "givens": 6, "signs": 5, "attempts": 3 })
    );
}

#[test]
fn generate_refuses_a_difficulty_that_is_not_offered() {
    let cases = [
        (
            ["--size", "4", "--style", "mixed", "--difficulty", "hard"],
            "puzzles of size 4 with 2 hands in the style mixed and of the difficulty hard",
        ),
        (
            [
                "--size",
                "6",
                "--style",
                "classic",
                "--difficulty",
                "master",
            ],
            "puzzles of size 6 with 2 hands in the style classic and of the difficulty master",
        ),
        (
            ["--size", "14", "--style", "classic", "--difficulty", "easy"],
            "puzzles of size 14 with 2 hands",
        ),
    ];
    for (args, request) in cases {
        // No seed is announced for a puzzle that is not made.
        assert_eq!(
            failure(&[&["generate"], &args[..]].concat(), ""),
            format!("guchopa: {request} are not offered\n{OFFERED}")
        );
    }
}

#[test]
fn a_generated_puzzle_can_be_piped_into_solve() {
    let (puzzle, _) = generated(&["generate", "--size", "6", "--seed", "1"]);
    assert_eq!(output(&["solve"], &puzzle), SEED_1_SOLUTION);
    assert_eq!(output(&["solve", "-"], &puzzle), SEED_1_SOLUTION);
    assert_eq!(output(&["solve", "--count", "2"], &puzzle), "1\n");
}

#[test]
fn every_size_and_style_gives_a_puzzle_with_one_solution() {
    for size in ["4", "6", "8", "10", "12"] {
        for style in ["mixed", "sign-heavy", "classic"] {
            let args = ["generate", "--size", size, "--seed", "7", "--style", style];
            let (text, _) = generated(&args);
            let puzzle: Puzzle = text.parse().expect("the output is a puzzle");
            assert_eq!(puzzle.size().to_string(), size);
            assert_eq!(puzzle.signs().count() == 0, style == "classic", "{text}");
            assert_eq!(
                puzzle.givens().count() == 1,
                style == "sign-heavy",
                "{text}"
            );
            assert_eq!(output(&["solve", "--count", "2"], &text), "1\n");
        }
    }
}

#[test]
fn generate_prints_json_with_the_solution_and_the_seed() {
    let args = ["generate", "--size", "6", "--seed", "1", "--format", "json"];
    let text = output(&args, "");
    assert!(text.ends_with('\n') && text.trim_end().lines().count() == 1);
    let value: Value = serde_json::from_str(&text).expect("the output is JSON");
    let Value::Object(fields) = &value else {
        panic!("the output is an object: {value}");
    };
    let keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    let mut expected = [
        "puzzle",
        "solution",
        "difficulty",
        "seed",
        "style",
        "stats",
        "generatorVersion",
    ];
    expected.sort_unstable();
    assert_eq!(keys, expected);

    let puzzle: Puzzle = serde_json::from_value(value["puzzle"].clone()).expect("a puzzle");
    assert_eq!(format!("{puzzle}\n"), SEED_1);
    let grid: Grid = serde_json::from_value(value["solution"].clone()).expect("a board");
    let solution = Solution::new(puzzle.rules(), &grid).expect("a full board");
    assert_eq!(format!("{solution}\n"), SEED_1_SOLUTION);
    assert_eq!(value["difficulty"], json!("medium"));
    assert_eq!(value["seed"], json!("1"));
    assert_eq!(value["style"], json!("mixed"));
    assert_eq!(
        value["stats"],
        json!({ "givens": 7, "signs": 2, "attempts": 1 })
    );
    assert_eq!(value["generatorVersion"], json!(GENERATOR_VERSION));
}

#[test]
fn the_seed_in_json_is_text_so_that_no_digit_is_lost() {
    let seed = u64::MAX.to_string();
    let args = [
        "generate",
        "--size",
        "4",
        "--seed",
        &seed,
        "--style",
        "sign-heavy",
        "--format",
        "json",
    ];
    let value: Value = serde_json::from_str(&output(&args, "")).expect("the output is JSON");
    assert_eq!(value["seed"], json!(seed));
    assert_eq!(value["style"], json!("sign-heavy"));
    assert_eq!(value["stats"]["givens"], json!(1));
}

#[test]
fn generate_without_a_seed_announces_the_seed_it_took() {
    let run = run(&["generate", "--size", "4"]);
    assert_eq!(run.code, 0);
    // The seed comes first, then the rating of the puzzle.
    let (seed, rating) = run
        .stderr
        .strip_prefix("seed: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .and_then(|rest| rest.split_once("\ndifficulty: "))
        .unwrap_or_else(|| panic!("a line with the seed and one more: {:?}", run.stderr));
    assert!(seed.parse::<u64>().is_ok(), "{seed}");
    // The announced seed gives the same puzzle again.
    let again = generated(&["generate", "--size", "4", "--seed", seed]);
    assert_eq!(again, (run.stdout, rating.to_owned()));
}

#[test]
fn generate_makes_puzzles_of_the_game_that_is_asked_for() {
    let base = ["generate", "--size", "6", "--seed", "1"];
    // The game with two hands is the one that nobody has to ask for.
    assert_eq!(
        generated(&[&base[..], &["--hands", "2"]].concat()),
        generated(&base)
    );
    let three = [&base[..], &["--hands", "3"]].concat();
    assert_eq!(
        generated(&three),
        (THREE_HAND_SEED_1.to_owned(), String::from("master"))
    );

    // In JSON the rules name the game, and 2 stands for scissors.
    let text = output(&[&three[..], &["--format", "json"]].concat(), "");
    let value: Value = serde_json::from_str(&text).expect("the output is JSON");
    assert_eq!(value["puzzle"]["rules"], json!({ "hands": 3 }));
    assert_eq!(value["puzzle"]["givens"][2][1], json!(2));
    let puzzle: Puzzle = serde_json::from_value(value["puzzle"].clone()).expect("a puzzle");
    assert_eq!(format!("{puzzle}\n"), THREE_HAND_SEED_1);
    let grid: Grid = serde_json::from_value(value["solution"].clone()).expect("a board");
    let solution = Solution::new(puzzle.rules(), &grid).expect("a full board");
    assert_eq!(
        output(&["solve"], THREE_HAND_SEED_1),
        format!("{solution}\n")
    );
    assert_eq!(value["difficulty"], json!("master"));
    assert_eq!(value["generatorVersion"], json!(GENERATOR_VERSION));
}

#[test]
fn a_three_hand_puzzle_can_be_piped_into_the_other_commands() {
    // The puzzle names its game in its first line, and the other commands
    // read it from there.
    let cases = [
        ("6", "mixed", Some("master")),
        ("6", "classic", Some("easy")),
        ("6", "sign-heavy", None),
        ("9", "mixed", Some("medium")),
        ("9", "mixed", Some("expert")),
        ("9", "sign-heavy", Some("hard")),
        ("9", "classic", None),
    ];
    for (size, style, difficulty) in cases {
        let args = ["generate", "--hands", "3", "--seed", "2"];
        let line = ["--size", size, "--style", style];
        let difficulty: Vec<&str> = difficulty
            .into_iter()
            .flat_map(|difficulty| ["--difficulty", difficulty])
            .collect();
        let args = [&args[..], &line, &difficulty].concat();
        let (puzzle, rating) = generated(&args);
        assert!(puzzle.starts_with("hands=3\n+"), "{puzzle}");
        assert!(difficulty.get(1).is_none_or(|&asked| asked == rating));

        assert_eq!(output(&["solve", "--count", "2"], &puzzle), "1\n");
        let solution = output(&["solve"], &puzzle);
        assert!(solution.starts_with("hands=3\n+"), "{solution}");
        let report = output(&["rate"], &puzzle);
        let first = report.lines().next().expect("a first line");
        assert_eq!(first, format!("difficulty: {rating}"), "{args:?}");
        // The hint on the givens is the first step of the rating.
        let hint: Value = serde_json::from_str(&output(&["hint", "--format", "json"], &puzzle))
            .expect("the output is JSON");
        let technique = hint["step"]["technique"].as_str().expect("a step");
        let steps = output(&["rate", "--steps"], &puzzle);
        let (_, steps) = steps.split_once("\n\n").expect("an empty line");
        assert_eq!(steps.split_whitespace().nth(1), Some(technique), "{args:?}");
    }
}

/// What the program offers with two hands, as the message about a request
/// that it does not serve lists it.
const OFFERED: &str = "\
offered:
  size 4: mixed (easy, medium, expert); sign-heavy (easy, medium, expert, master); classic (easy)
  size 6: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium)
  size 8: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, master)
  size 10: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, hard, master)
  size 12: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, medium, hard, master)
";

/// What it offers with three hands.
const OFFERED_WITH_THREE_HANDS: &str = "\
offered:
  size 6: mixed (easy, medium, hard, master); \
sign-heavy (easy, medium, hard, master); classic (easy)
  size 9: mixed (easy, medium, hard, expert, master); \
sign-heavy (easy, medium, hard, expert, master); classic (easy, hard, master)
";

#[test]
fn generate_refuses_what_the_three_hand_game_does_not_offer() {
    let cases: [(&[&str], &str); 6] = [
        // Sizes of the other game and of none, and the largest one of this
        // game, whose boards the generator draws.
        (&["--size", "4"], "puzzles of size 4 with 3 hands"),
        (&["--size", "8"], "puzzles of size 8 with 3 hands"),
        (&["--size", "0"], "puzzles of size 0 with 3 hands"),
        (&["--size", "12"], "puzzles of size 12 with 3 hands"),
        (
            &["--size", "6", "--difficulty", "expert"],
            "puzzles of size 6 with 3 hands in the style mixed and of the difficulty expert",
        ),
        (
            &[
                "--size",
                "9",
                "--style",
                "classic",
                "--difficulty",
                "medium",
            ],
            "puzzles of size 9 with 3 hands in the style classic and of the difficulty medium",
        ),
    ];
    for (args, request) in cases {
        // No seed is announced for a puzzle that is not made.
        assert_eq!(
            failure(&[&["generate", "--hands", "3"], args].concat(), ""),
            format!("guchopa: {request} are not offered\n{OFFERED_WITH_THREE_HANDS}")
        );
    }
}

#[test]
fn generate_refuses_sizes_that_are_not_offered() {
    // Boards of 9x9 belong to the three-hand game.
    for size in ["0", "2", "5", "9", "14", "16", "255"] {
        // No seed is announced for a puzzle that is not made.
        assert_eq!(
            failure(&["generate", "--size", size], ""),
            format!("guchopa: puzzles of size {size} with 2 hands are not offered\n{OFFERED}")
        );
    }
}

#[test]
fn a_malformed_command_line_is_a_usage_error() {
    let cases: [&[&str]; 19] = [
        &[],
        &["generate"],
        &["generate", "--size", "six"],
        &["generate", "--size", "256"],
        &["generate", "--size", "6", "--seed", "-1"],
        &["generate", "--size", "6", "--seed", "18446744073709551616"],
        &["generate", "--size", "6", "--style", "easy"],
        &["generate", "--size", "6", "--difficulty", "classic"],
        &["generate", "--size", "6", "--difficulty", "Easy"],
        &["generate", "--size", "6", "--format", "xml"],
        &["generate", "--size", "6", "--hands", "4"],
        &["generate", "--size", "6", "--hands", "three"],
        &["solve", "--count", "0"],
        &["rate", "one.txt", "two.txt"],
        &["rate", "--format", "json"],
        &["hint", "--format", "xml"],
        &["hint", "--board"],
        &["hint", "--notes"],
        &["hint", "one.txt", "two.txt"],
    ];
    for args in cases {
        let run = run(args);
        assert_eq!(run.code, 2, "{args:?}");
        assert_eq!(run.stdout, "", "{args:?}");
        // The parser of the command line points to the help.
        assert!(run.stderr.contains("--help"), "{args:?}: {}", run.stderr);
    }
}

#[test]
fn solve_reads_a_file() {
    let path = file("seed-1.txt", SEED_1);
    let path = path.to_str().expect("the path is text");
    assert_eq!(output(&["solve", path], ""), SEED_1_SOLUTION);
    // The file wins over standard input.
    assert_eq!(output(&["solve", path], BLANK), SEED_1_SOLUTION);
}

#[test]
fn solve_says_that_a_puzzle_has_no_solution() {
    assert_eq!(
        failure(&["solve"], IMPOSSIBLE),
        "guchopa: the puzzle has no solution\n"
    );
    assert_eq!(output(&["solve", "--count", "2"], IMPOSSIBLE), "0\n");
}

#[test]
fn solve_says_that_a_puzzle_has_more_than_one_solution() {
    assert_eq!(
        failure(&["solve"], BLANK),
        "guchopa: the puzzle has more than one solution\n"
    );
}

#[test]
fn solve_counts_the_solutions_up_to_the_limit() {
    assert_eq!(output(&["solve", "--count", "1"], BLANK), "1\n");
    assert_eq!(output(&["solve", "--count", "89"], BLANK), "89\n");
    assert_eq!(output(&["solve", "--count", "1000"], BLANK), "90\n");
    let limit = u64::MAX.to_string();
    assert_eq!(output(&["solve", "--count", &limit], BLANK), "90\n");
    let path = file("blank.txt", BLANK);
    let path = path.to_str().expect("the path is text");
    assert_eq!(output(&["solve", "--count", "100", path], ""), "90\n");
    assert_eq!(output(&["solve", path, "--count", "100"], ""), "90\n");
}

#[test]
fn solve_serves_the_three_hand_game() {
    assert_eq!(output(&["solve"], THREE_HANDS), THREE_HANDS_SOLUTION);
    assert_eq!(output(&["solve", "--count", "9"], THREE_HANDS), "1\n");
    let path = file("three-hands.txt", THREE_HANDS);
    let path = path.to_str().expect("the path is text");
    assert_eq!(output(&["solve", path], ""), THREE_HANDS_SOLUTION);

    // Without one of its signs the puzzle has more solutions, and with a
    // third rock in its last row it has none.
    let loose = THREE_HANDS.replacen("R>.", "R .", 1);
    assert_eq!(
        failure(&["solve"], &loose),
        "guchopa: the puzzle has more than one solution\n"
    );
    assert_eq!(output(&["solve", "--count", "2"], &loose), "2\n");
    let full = THREE_HANDS.replacen("R>. . . S . |", "R>. R . S R |", 1);
    assert_eq!(
        failure(&["solve"], &full),
        "guchopa: the puzzle has no solution\n"
    );
    assert_eq!(output(&["solve", "--count", "2"], &full), "0\n");

    // A text that is no puzzle of that game is reported as such.
    let broken = THREE_HANDS.replacen('S', "Q", 1);
    let message = failure(&["solve"], &broken);
    assert!(message.contains("'Q' is not a cell"), "{message}");
}

#[test]
fn solve_reports_where_a_text_is_not_a_puzzle() {
    let broken = SEED_1.replace("| . R . . . . |", "| . Q . . . . |");
    assert_eq!(
        failure(&["solve"], &broken),
        "guchopa: standard input: line 4, column 5: 'Q' is not a cell: \
         expected `.`, `R`, `P` or `S`\n"
    );
    assert_eq!(
        failure(&["solve", "--count", "3"], ""),
        "guchopa: standard input: line 1, column 1: the text holds no puzzle\n"
    );
    // Scissors are not in play without the line `hands=3`.
    let scissors = BLANK.replacen('.', "S", 1);
    let message = failure(&["solve"], &scissors);
    assert!(
        message.starts_with("guchopa: standard input: line 2, column 3: "),
        "{message}"
    );

    let path = file("broken.txt", "+---+\n");
    let path = path.to_str().expect("the path is text");
    let message = failure(&["solve", path], "");
    assert!(
        message.starts_with(&format!("guchopa: {path}: line 1, column 1: ")),
        "{message}"
    );
}

#[test]
fn solve_reports_a_file_that_cannot_be_read() {
    let missing = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-such-file.txt");
    let missing = missing.to_str().expect("the path is text");
    let message = failure(&["solve", missing], "");
    assert!(
        message.starts_with(&format!("guchopa: {missing}: ")),
        "{message}"
    );

    let binary = file("binary.txt", "");
    fs::write(&binary, [0xff, 0xfe, 0x00]).expect("the file can be written");
    let binary = binary.to_str().expect("the path is text");
    let message = failure(&["solve", binary], "");
    assert!(
        message.starts_with(&format!("guchopa: {binary}: ")),
        "{message}"
    );
}

#[test]
fn the_program_names_itself_and_its_version() {
    let version = output(&["--version"], "");
    assert_eq!(version, format!("guchopa {}\n", env!("CARGO_PKG_VERSION")));
    let help = output(&["--help"], "");
    for command in ["generate", "solve", "rate", "hint"] {
        assert!(help.contains(command), "{command}: {help}");
    }
}

/// What `rate` prints for [`SEED_1`] before the list of the steps.
const SEED_1_RATING: &str = "\
difficulty: medium
steps: 24
  pair               12
  sandwich            3
  sign                1
  quota-full          6
  equal-pair-capped   1
  last-one            1
";

#[test]
fn rate_prints_the_difficulty_and_counts_the_steps() {
    assert_eq!(output(&["rate"], SEED_1), SEED_1_RATING);
    assert_eq!(output(&["rate", "-"], SEED_1), SEED_1_RATING);
    let path = file("rate-seed-1.txt", SEED_1);
    let path = path.to_str().expect("the path is text");
    // The file wins over standard input.
    assert_eq!(output(&["rate", path], BLANK), SEED_1_RATING);
}

/// Puts the hand of every entry of the form `r2c3=P` in `words` into the
/// board `text`, where the cell has to be empty.
fn enter<'a>(text: &str, words: impl Iterator<Item = &'a str>) -> String {
    let mut lines: Vec<Vec<char>> = text.lines().map(|line| line.chars().collect()).collect();
    // The line that names the three-hand game stands before the box.
    let frame = usize::from(text.starts_with("hands="));
    for word in words {
        let entry = word.strip_prefix('r').and_then(|rest| rest.split_once('c'));
        let (row, rest) = entry.unwrap_or_else(|| panic!("{word} is no entry"));
        let (col, hand) = rest.split_once('=').expect("an entry places a hand");
        let row: usize = row.parse().expect("a row");
        let col: usize = col.parse().expect("a column");
        let cell = &mut lines[frame + 2 * row - 1][2 * col];
        assert_eq!(*cell, '.', "{word} fills a cell that is not empty");
        *cell = hand.chars().next().expect("a hand");
    }
    let lines: Vec<String> = lines.into_iter().map(String::from_iter).collect();
    lines.join("\n") + "\n"
}

#[test]
fn rate_lists_every_step() {
    let report = output(&["rate", "--steps"], SEED_1);
    let (rating, steps) = report.split_once("\n\n").expect("an empty line");
    assert_eq!(format!("{rating}\n"), SEED_1_RATING);
    let steps: Vec<&str> = steps.lines().collect();
    assert_eq!(steps.len(), 24);
    assert_eq!(
        steps[..4],
        [
            "  1  pair              r4c3=P r4c6=P",
            "  2  sandwich          r4c1=R",
            "  3  quota-full        r4c2=P",
            "  4  equal-pair-capped r5c3=R r6c3=R",
        ]
    );
    assert_eq!(steps[10], " 11  last-one          r2c6=P");
    assert_eq!(steps[23], " 24  pair              r1c6=P");

    // The steps are numbered and name a technique each, and their entries
    // fill the puzzle to its solution.
    let mut entries = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let mut words = step.split_whitespace();
        assert_eq!(words.next(), Some(&*(index + 1).to_string()), "{step}");
        assert!(words.next().is_some(), "{step}");
        entries.extend(words);
    }
    assert_eq!(entries.len(), 36 - 7);
    let solved = enter(SEED_1, entries.into_iter());
    // The solution is drawn without the signs of the puzzle.
    assert_eq!(solved.replace('=', " "), SEED_1_SOLUTION);
}

#[test]
fn a_generated_puzzle_can_be_piped_into_rate() {
    for (size, style) in [
        ("4", "classic"),
        ("6", "mixed"),
        ("8", "sign-heavy"),
        ("10", "mixed"),
        ("12", "classic"),
    ] {
        let args = ["generate", "--size", size, "--seed", "3", "--style", style];
        let (puzzle, announced) = generated(&args);
        let report = output(&["rate", "--steps"], &puzzle);
        let rating = report.lines().next().expect("a first line");
        let rating = rating.strip_prefix("difficulty: ").expect("the difficulty");
        // A generated puzzle is never unrated.
        let tiers = ["easy", "medium", "hard", "expert", "master"];
        assert!(tiers.contains(&rating), "{report}");
        assert_eq!(rating, announced);
    }
}

#[test]
fn rate_follows_a_what_if_of_any_length() {
    let report = output(&["rate", "--steps"], LONG_WHAT_IFS);
    let (rating, steps) = report.split_once("\n\n").expect("an empty line");
    assert_eq!(
        rating,
        "\
difficulty: master
steps: 30
  pair               14
  sandwich            2
  sign                3
  quota-full          7
  equal-pair-capped   2
  what-if-long        2"
    );
    let steps: Vec<&str> = steps.lines().collect();
    assert_eq!(
        steps[..3],
        [
            "  1  what-if-long      r4c5=P  (chain of 6)",
            "  2  what-if-long      r2c3=P  (chain of 15)",
            "  3  equal-pair-capped r3c3=R r4c3=R",
        ]
    );
}

#[test]
fn rate_calls_a_puzzle_beyond_the_techniques_unrated() {
    // The puzzle has one solution, so this is no failure. The solver stops
    // after one step, because no what-if of any length is left.
    assert_eq!(output(&["solve", "--count", "2"], UNRATED), "1\n");
    assert_eq!(
        output(&["rate", "--steps"], UNRATED),
        "\
difficulty: unrated
steps: 1 (34 cells left empty)
  what-if-long        1

  1  what-if-long      r4c5=R  (chain of 15)
"
    );
    // Without a step there is no list.
    let nothing = "difficulty: unrated\nsteps: 0 (35 cells left empty)\n";
    assert_eq!(output(&["rate"], STUCK), nothing);
    assert_eq!(output(&["rate", "--steps"], STUCK), nothing);
}

#[test]
fn rate_fails_for_a_puzzle_without_exactly_one_solution() {
    assert_eq!(
        failure(&["rate"], BLANK),
        "guchopa: the puzzle has more than one solution\n"
    );
    assert_eq!(
        failure(&["rate", "--steps"], IMPOSSIBLE),
        "guchopa: the puzzle has no solution\n"
    );
}

#[test]
fn rate_and_hint_refuse_what_solve_refuses() {
    let broken = SEED_1.replace("| . R . . . . |", "| . Q . . . . |");
    let missing = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-such-file.txt");
    let missing = missing.to_str().expect("the path is text");
    let loose = THREE_HANDS.replacen("R>.", "R .", 1);
    let full = THREE_HANDS.replacen("R>. . . S . |", "R>. R . S R |", 1);
    for command in ["rate", "hint"] {
        assert_eq!(
            failure(&[command], &broken),
            "guchopa: standard input: line 4, column 5: 'Q' is not a cell: \
             expected `.`, `R`, `P` or `S`\n"
        );
        let message = failure(&[command, missing], "");
        assert!(
            message.starts_with(&format!("guchopa: {missing}: ")),
            "{message}"
        );
        assert_eq!(
            failure(&[command], &loose),
            "guchopa: the puzzle has more than one solution\n"
        );
        assert_eq!(
            failure(&[command], &full),
            "guchopa: the puzzle has no solution\n"
        );
    }
}

#[test]
fn rate_serves_the_three_hand_game() {
    let report = output(&["rate", "--steps"], THREE_HANDS);
    let (rating, steps) = report.split_once("\n\n").expect("an empty line");
    // The techniques stand in the order of the ladder of their game.
    assert_eq!(
        rating,
        "\
difficulty: hard
steps: 29
  sign                 7
  last-hand           17
  last-place           1
  linked-last-hand     2
  chained-last-place   1
  line-count           1"
    );
    assert_eq!(output(&["rate"], THREE_HANDS), format!("{rating}\n"));
    let steps: Vec<&str> = steps.lines().collect();
    assert_eq!(steps.len(), 29);
    assert_eq!(steps[0], "  1  sign               r6c2=S");
    assert_eq!(steps[13], " 14  chained-last-place r2c2=S r2c5=S");
    let entries = steps
        .iter()
        .flat_map(|step| step.split_whitespace().skip(2));
    let solved = enter(THREE_HANDS, entries);
    let plain = |text: &str| text.replace(['=', '>', 'v', '^'], " ");
    assert_eq!(plain(&solved), plain(THREE_HANDS_SOLUTION));
}

#[test]
fn rate_calls_a_puzzle_that_needs_a_rectangle_expert() {
    let report = output(&["rate", "--steps"], EXPERT);
    let (rating, steps) = report.split_once("\n\n").expect("an empty line");
    assert_eq!(
        rating,
        "\
difficulty: expert
steps: 26
  pair               11
  sign                4
  quota-full          4
  equal-pair-capped   1
  last-one            4
  balanced-block      1
  rectangle           1"
    );
    let steps: Vec<&str> = steps.lines().collect();
    assert_eq!(
        steps[4],
        "  5  rectangle         r2c2=P r3c2=R r4c2=R r6c2=P"
    );
}

#[test]
fn rate_calls_a_puzzle_with_a_longer_list_of_ways_expert() {
    let report = output(&["rate", "--steps"], THREE_HANDS_EXPERT);
    let (rating, steps) = report.split_once("\n\n").expect("an empty line");
    assert_eq!(
        rating,
        "\
difficulty: expert
steps: 30
  sign                 6
  last-hand           19
  last-place           1
  linked-last-hand     2
  line-count           1
  long-line-fit        1"
    );
    let steps: Vec<&str> = steps.lines().collect();
    assert_eq!(steps[2], "  3  long-line-fit      r2c3!=R r3c3!=P");
}

#[test]
fn rate_writes_a_hand_that_is_ruled_out_in_a_form_of_its_own() {
    // None of these steps fills a cell, and the puzzle ends unrated with
    // every cell empty that was empty before.
    assert_eq!(
        output(&["rate", "--steps"], THREE_HANDS_UNRATED),
        "\
difficulty: unrated
steps: 5 (35 cells left empty)
  what-if-short        1
  what-if-long         4

  1  what-if-short      r4c3!=R  (chain of 4)
  2  what-if-long       r6c3!=P  (chain of 10)
  3  what-if-long       r6c2!=S  (chain of 12)
  4  what-if-long       r1c4!=R  (chain of 18)
  5  what-if-long       r6c5!=S  (chain of 20)
"
    );
}

#[test]
fn hint_explains_the_first_step_on_the_givens() {
    let hint = "\
pair (easy)
In row 4, the cells in columns 4 and 5 both hold rock. \
A third rock next to them would make three in a row.
So in row 4, columns 3 and 6 are paper.
";
    assert_eq!(output(&["hint"], SEED_1), hint);
    assert_eq!(output(&["hint", "--format", "text"], SEED_1), hint);
    // The board of the givens, spelled out.
    let path = file("hint-seed-1.txt", SEED_1);
    let path = path.to_str().expect("the path is text");
    assert_eq!(output(&["hint", path, "--board", path], ""), hint);
    assert_eq!(output(&["hint", "--board", path], SEED_1), hint);
    assert_eq!(output(&["hint", path, "--board", "-"], SEED_1), hint);
}

#[test]
fn hint_prints_json_in_the_shape_that_a_page_reads() {
    let hint = output(&["hint", "--format", "json"], SEED_1);
    assert!(hint.ends_with("}\n") && hint.lines().count() == 1, "{hint}");
    let hint: Value = serde_json::from_str(&hint).expect("the output is JSON");
    assert_eq!(
        hint,
        json!({
            "kind": "step",
            "step": {
                "technique": "pair",
                "actions": [
                    { "kind": "place", "cell": { "row": 3, "col": 2 }, "hand": 1 },
                    { "kind": "place", "cell": { "row": 3, "col": 5 }, "hand": 1 }
                ],
                "reason": {
                    "kind": "pair",
                    "line": { "row": 3 },
                    "cells": [{ "row": 3, "col": 3 }, { "row": 3, "col": 4 }],
                    "hand": 0
                }
            }
        })
    );
}

#[test]
fn hint_reads_the_board_of_the_player() {
    let puzzle = file("hint-puzzle.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    // The player has made the first step of the solver and one more entry.
    let entered = enter(SEED_1, ["r4c3=P", "r4c6=P", "r1c1=R"].into_iter());
    let board = file("hint-board.txt", &entered);
    let board = board.to_str().expect("the path is text");
    assert_eq!(
        output(&["hint", puzzle, "--board", board], ""),
        "\
sandwich (easy)
In column 1, the empty cell in row 4 lies between two cells that hold paper. \
A third paper there would make three in a row.
So row 4, column 1 is rock.
"
    );

    // The signs of a board are not read: the board may be drawn without.
    let plain = file("hint-board-plain.txt", &entered.replace('=', " "));
    let plain = plain.to_str().expect("the path is text");
    assert_eq!(
        output(&["hint", puzzle, "--board", plain], ""),
        output(&["hint", puzzle, "--board", board], "")
    );
}

#[test]
fn the_hints_lead_to_the_solution() {
    let puzzle = file("play-puzzle.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    let mut board = SEED_1.to_owned();
    let mut steps = 0;
    loop {
        let path = file("play-board.txt", &board);
        let path = path.to_str().expect("the path is text");
        let args = ["hint", puzzle, "--board", path, "--format", "json"];
        let hint: Value = serde_json::from_str(&output(&args, "")).expect("JSON");
        if hint["kind"] != "step" {
            assert_eq!(hint, json!({ "kind": "solved" }));
            assert_eq!(
                output(&["hint", puzzle, "--board", path], ""),
                "The board is solved.\n"
            );
            break;
        }
        let actions = hint["step"]["actions"].as_array().expect("the actions");
        let entries: Vec<String> = actions
            .iter()
            .map(|action| {
                assert_eq!(action["kind"], "place");
                let row = action["cell"]["row"].as_u64().expect("a row") + 1;
                let col = action["cell"]["col"].as_u64().expect("a column") + 1;
                let hand = if action["hand"] == 0 { 'R' } else { 'P' };
                format!("r{row}c{col}={hand}")
            })
            .collect();
        board = enter(&board, entries.iter().map(String::as_str));
        steps += 1;
        assert!(steps <= 36, "the game does not end");
    }
    assert_eq!(steps, 24);
    // The solution is drawn without the signs of the puzzle.
    assert_eq!(board.replace('=', " "), SEED_1_SOLUTION);
}

#[test]
fn hint_takes_the_output_of_solve_as_a_board() {
    let puzzle = file("solved-puzzle.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    let solution = output(&["solve", puzzle], "");
    let args = ["hint", puzzle, "--board", "-"];
    assert_eq!(output(&args, &solution), "The board is solved.\n");
    let args = ["hint", puzzle, "--board", "-", "--format", "json"];
    assert_eq!(output(&args, &solution), "{\"kind\":\"solved\"}\n");
}

#[test]
fn hint_names_the_wrong_entries() {
    let puzzle = file("wrong-puzzle.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    // The solution has a rock, a paper and a paper in these cells. The
    // first entry is right.
    let entered = enter(SEED_1, ["r1c1=R", "r6c1=R", "r1c2=R"].into_iter());
    let board = file("wrong-board.txt", &entered);
    let board = board.to_str().expect("the path is text");
    assert_eq!(
        output(&["hint", puzzle, "--board", board], ""),
        "2 entries are wrong: row 1, column 2; row 6, column 1.\n"
    );
    let args = ["hint", puzzle, "--board", board, "--format", "json"];
    let hint: Value = serde_json::from_str(&output(&args, "")).expect("JSON");
    assert_eq!(
        hint,
        json!({ "kind": "mistakes", "cells": [{ "row": 0, "col": 1 }, { "row": 5, "col": 0 }] })
    );
}

#[test]
fn hint_serves_the_three_hand_game() {
    let hint = "\
sign (easy)
In row 6, a > sign joins the cells in columns 1 and 2: the one in column 1 wins. \
The cell in column 1 holds rock, and rock beats scissors.
So row 6, column 2 is scissors.
";
    assert_eq!(output(&["hint"], THREE_HANDS), hint);

    let puzzle = file("three-hands-puzzle.txt", THREE_HANDS);
    let puzzle = puzzle.to_str().expect("the path is text");
    let args = ["hint", puzzle, "--board", "-"];
    assert_eq!(output(&args, THREE_HANDS), hint);
    assert_eq!(
        output(&args, THREE_HANDS_SOLUTION),
        "The board is solved.\n"
    );
    let wrong = enter(THREE_HANDS, ["r1c1=S", "r1c2=P", "r6c6=R"].into_iter());
    assert_eq!(
        output(&args, &wrong),
        "2 entries are wrong: row 1, column 1; row 6, column 6.\n"
    );

    // Of a board only the hands are read: it may be drawn without its signs.
    // Without the line that names the game it is read as a board of two hands.
    // That serves for this one, which has no scissors. A board with scissors is
    // refused then, and so is one of 9x9, a size that two hands do not have.
    let unrated = file("three-hands-unrated.txt", THREE_HANDS_UNRATED);
    let unrated = unrated.to_str().expect("the path is text");
    let plain = THREE_HANDS_UNRATED.replace(['=', '>', '<', 'v', '^'], " ");
    let plain = plain.strip_prefix("hands 3\n").expect("the game");
    assert_eq!(
        output(&["hint", unrated, "--board", "-"], plain),
        output(&["hint"], THREE_HANDS_UNRATED)
    );

    let json = output(&["hint", "--format", "json"], THREE_HANDS_UNRATED);
    let json: Value = serde_json::from_str(&json).expect("the output is JSON");
    assert_eq!(json["kind"], "step");
    assert_eq!(
        json["step"]["actions"],
        json!([{ "kind": "eliminate", "cell": { "row": 3, "col": 2 }, "hand": 0 }])
    );
    assert_eq!(json["step"]["reason"]["contradiction"]["kind"], "no-hand");
}

#[test]
fn hint_reads_the_notes_of_the_player() {
    let puzzle = file("noted-puzzle.txt", THREE_HANDS_NOTED);
    let puzzle = puzzle.to_str().expect("the path is text");
    let first = output(&["hint", puzzle], "");
    assert_eq!(
        first.lines().skip(2).collect::<Vec<_>>(),
        [
            "So row 2, column 5 cannot be rock.",
            "In the notes, write PS (paper or scissors) for row 2, column 5.",
        ]
    );
    // Notes that leave nothing out change nothing.
    let args = ["hint", puzzle, "--notes", "-"];
    assert_eq!(output(&args, NO_NOTES), first);
    let all = NO_NOTES.replacen(". . . . . .", "PRS . . . . .", 2);
    assert_eq!(output(&args, &all), first);

    // Once the note says what the hint has said, the next step is another.
    let noted = NO_NOTES.replacen("\n. . . . .", "\n. . . . SP", 1);
    let second = output(&args, &noted);
    assert_eq!(
        second.lines().last(),
        Some("So row 2, column 5 is paper."),
        "{second}"
    );
    // A certificate can rest on a note, which JSON names as such.
    let args = ["hint", puzzle, "--notes", "-", "--format", "json"];
    assert!(output(&args, &noted).contains("\"noted\""));
}

#[test]
fn hint_reads_a_board_with_its_notes() {
    let puzzle = file("noted-board-puzzle.txt", THREE_HANDS_NOTED);
    let puzzle = puzzle.to_str().expect("the path is text");
    let entered = enter(THREE_HANDS_NOTED, ["r2c5=P"].into_iter());
    let board = file("noted-board.txt", &entered);
    let board = board.to_str().expect("the path is text");
    let args = ["hint", puzzle, "--board", board, "--notes", "-"];
    let hint = output(&args, NO_NOTES);
    assert_eq!(hint, output(&args[..4], ""));
    // The token of a filled cell is not looked at, whatever it is.
    let noted = NO_NOTES.replacen("\n. . . . .", "\n. . #1 . RR", 1);
    assert_eq!(output(&args, &noted), hint);
}

#[test]
fn hint_reports_where_the_notes_do_not_fit_the_board() {
    let puzzle = file("notes-errors.txt", THREE_HANDS_NOTED);
    let puzzle = puzzle.to_str().expect("the path is text");
    let args = ["hint", puzzle, "--notes", "-"];
    let cases = [
        (
            NO_NOTES.replacen("\n. . .", "\n. . X", 2),
            // The given hand in the third cell of the second row hides one.
            "line 3, token 3: 'X' is not a hand: a note is `.` or made of the letters `R`, `P` \
             and `S`",
        ),
        (
            NO_NOTES.replacen(". .", ". RPR", 1),
            "line 1, token 2: the hand 'R' stands there twice",
        ),
        (
            NO_NOTES.replacen(". .", ".", 1),
            "line 1: the row has too few tokens: 5 instead of 6",
        ),
        (
            NO_NOTES.replacen(". .", ". . .", 1),
            "line 1, token 7: the row goes on after the 6 columns of the board",
        ),
        (
            NO_NOTES.replacen(". . . . . .\n", "", 1),
            "line 5: the notes have too few rows: 5 instead of 6",
        ),
        (
            format!("{NO_NOTES}{NO_NOTES}"),
            "line 7: the notes go on after the 6 rows of the board",
        ),
        (
            String::new(),
            "line 1: the notes have too few rows: 0 instead of 6",
        ),
    ];
    for (notes, message) in cases {
        assert_eq!(
            failure(&args, &notes),
            format!("guchopa: standard input: {message}\n")
        );
    }
    // The file is named, and so is one that cannot be read.
    let broken = file("notes-broken.txt", ".\n");
    let broken = broken.to_str().expect("the path is text");
    assert_eq!(
        failure(&["hint", puzzle, "--notes", broken], ""),
        format!("guchopa: {broken}: line 1: the row has too few tokens: 1 instead of 6\n")
    );
    let missing = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-such-file.txt");
    let missing = missing.to_str().expect("the path is text");
    let message = failure(&["hint", puzzle, "--notes", missing], "");
    assert!(
        message.starts_with(&format!("guchopa: {missing}: ")),
        "{message}"
    );
}

#[test]
fn hint_reads_no_notes_with_two_hands() {
    let puzzle = file("notes-two-hands.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    let hint = output(&["hint", puzzle], "");
    for notes in [NO_NOTES, "RPS\n", "no notes at all\n"] {
        assert_eq!(output(&["hint", puzzle, "--notes", "-"], notes), hint);
    }
}

/// What a line of the text of a hint says to write into the notes, as the
/// row and the column of every cell, counted from 0, with its new note.
fn written(line: &str) -> Vec<(usize, usize, String)> {
    let numbers = |text: &str| -> Vec<usize> {
        let digits = text.split(|c: char| !c.is_ascii_digit());
        digits.filter_map(|number| number.parse().ok()).collect()
    };
    let (start, parts) = line.split_once("write ").expect("what to write");
    let mut cells = Vec::new();
    for part in parts.split(", and ").flat_map(|part| part.split("), ")) {
        let (note, rest) = part.split_once(" (").expect("the hands by name");
        let place = rest.split_once(") ").expect("the cells").1;
        match numbers(start)[..] {
            // One cell by its row and its column.
            [] => match numbers(place)[..] {
                [row, col] => cells.push((row - 1, col - 1, note.to_owned())),
                _ => panic!("{line}"),
            },
            // Cells of the line that the start of the sentence names.
            [index] => cells.extend(numbers(place).into_iter().map(|at| {
                let (row, col) = if start.contains(" of row ") {
                    (index, at)
                } else {
                    (at, index)
                };
                (row - 1, col - 1, note.to_owned())
            })),
            _ => panic!("{line}"),
        }
    }
    cells
}

#[test]
fn the_hints_and_the_notes_lead_to_the_solution() {
    let puzzle = file("follow-puzzle.txt", THREE_HANDS_NOTES);
    let puzzle = puzzle.to_str().expect("the path is text");
    let mut board = THREE_HANDS_NOTES.to_owned();
    let mut notes = vec![vec![String::from("."); 6]; 6];
    let mut steps = 0;
    let mut kept = 0;
    loop {
        let path = file("follow-board.txt", &board);
        let path = path.to_str().expect("the path is text");
        let rows: Vec<String> = notes.iter().map(|row| row.join(" ")).collect();
        let args = ["hint", puzzle, "--board", path, "--notes", "-"];
        let text = output(&args, &rows.join("\n"));
        if text == "The board is solved.\n" {
            break;
        }
        steps += 1;
        assert!(steps <= 60, "the game does not end");

        let json = output(
            &[&args[..], &["--format", "json"]].concat(),
            &rows.join("\n"),
        );
        let hint: Value = serde_json::from_str(&json).expect("the output is JSON");
        let actions = hint["step"]["actions"].as_array().expect("the actions");
        let placed = actions.iter().filter(|action| action["kind"] == "place");
        let entries: Vec<String> = placed
            .map(|action| {
                let row = action["cell"]["row"].as_u64().expect("a row") + 1;
                let col = action["cell"]["col"].as_u64().expect("a column") + 1;
                let hand = action["hand"].as_u64().expect("a hand") as usize;
                format!("r{row}c{col}={}", ["R", "P", "S"][hand])
            })
            .collect();
        board = enter(&board, entries.iter().map(String::as_str));
        for line in text.lines().filter(|line| line.starts_with("In the notes")) {
            for (row, col, note) in written(line) {
                notes[row][col] = note;
                kept += 1;
            }
        }
    }
    // The game goes the way of the rating, which rules three hands out.
    let report = output(&["rate", "--steps"], THREE_HANDS_NOTES);
    assert!(report.starts_with(&format!("difficulty: hard\nsteps: {steps}\n")));
    assert_eq!(report.matches("!=").count(), kept);
    let plain = |text: &str| text.replace(['=', '>', '<', 'v', '^'], " ");
    let solution = output(&["solve"], THREE_HANDS_NOTES);
    assert_eq!(plain(&board), plain(&solution));
}

#[test]
fn hint_says_when_no_technique_finds_a_step() {
    assert_eq!(
        output(&["hint"], STUCK),
        "No technique finds a step on this board.\n"
    );
    assert_eq!(
        output(&["hint", "--format", "json"], STUCK),
        "{\"kind\":\"stuck\"}\n"
    );
    // The other puzzle has one step, and nothing helps after it.
    let hint = output(&["hint"], UNRATED);
    assert_eq!(
        hint.lines().last(),
        Some("So row 4, column 5 cannot hold paper: it is rock.")
    );
    let path = file("unrated.txt", UNRATED);
    let path = path.to_str().expect("the path is text");
    let entered = enter(UNRATED, ["r4c5=R"].into_iter());
    assert_eq!(
        output(&["hint", path, "--board", "-"], &entered),
        "No technique finds a step on this board.\n"
    );
}

#[test]
fn hint_tells_a_what_if_of_any_length() {
    // The what-if is told deduction by deduction: the first of them fills
    // three cells, and the last two disagree about a cell.
    let hint = output(&["hint"], LONG_WHAT_IFS);
    let lines: Vec<&str> = hint.lines().collect();
    assert_eq!(lines.len(), 11, "{hint}");
    assert_eq!(lines[0], "what-if-long (master), a chain of 6 deductions");
    assert_eq!(lines[1], "Suppose row 4, column 5 holds rock. That forces:");
    assert!(lines[2].starts_with("  - In row 4, columns 1 and 3 are paper and column 2 is rock: "));
    assert_eq!(lines[3], "Which in turn forces at the same time:");
    assert_eq!(
        lines[7..],
        [
            "Now row 5, column 3 would have to be paper and rock at once:",
            "  - paper, because in row 5, the cells in columns 1 and 2 both hold rock. A third \
             rock next to them would make three in a row.",
            "  - rock, because in column 3, the cells in rows 3 and 4 both hold paper. A third \
             paper next to them would make three in a row.",
            "So row 4, column 5 cannot hold rock: it is paper.",
        ]
    );
    // After that step the shortest what-if of the board has fifteen.
    let path = file("long-what-ifs.txt", LONG_WHAT_IFS);
    let path = path.to_str().expect("the path is text");
    let entered = enter(LONG_WHAT_IFS, ["r4c5=P"].into_iter());
    let hint = output(&["hint", path, "--board", "-"], &entered);
    let lines: Vec<&str> = hint.lines().collect();
    assert_eq!(lines[0], "what-if-long (master), a chain of 15 deductions");
    assert_eq!(lines[1], "Suppose row 2, column 3 holds rock. That forces:");
    assert_eq!(
        lines.last(),
        Some(&"So row 2, column 3 cannot hold rock: it is paper.")
    );
}

#[test]
fn hint_fails_for_a_puzzle_without_exactly_one_solution() {
    assert_eq!(
        failure(&["hint"], BLANK),
        "guchopa: the puzzle has more than one solution\n"
    );
    assert_eq!(
        failure(&["hint", "--format", "json"], IMPOSSIBLE),
        "guchopa: the puzzle has no solution\n"
    );
}

#[test]
fn hint_refuses_a_board_that_is_not_one_of_the_puzzle() {
    let puzzle = file("other-puzzle.txt", SEED_1);
    let puzzle = puzzle.to_str().expect("the path is text");
    let small = file("other-small.txt", BLANK);
    let small = small.to_str().expect("the path is text");
    assert_eq!(
        failure(&["hint", puzzle, "--board", small], ""),
        "guchopa: the board has 4 rows and columns, but the puzzle has 6\n"
    );

    // A board holds the givens of its puzzle.
    let without = SEED_1.replacen("| . R . . . . |", "| . . . . . . |", 1);
    let args = ["hint", puzzle, "--board", "-"];
    assert_eq!(
        failure(&args, &without),
        "guchopa: the board does not hold the given hand of the puzzle in row 2, column 2\n"
    );
    let changed = SEED_1.replacen("| . R . . . . |", "| . P . . . . |", 1);
    assert_eq!(
        failure(&args, &changed),
        "guchopa: the board does not hold the given hand of the puzzle in row 2, column 2\n"
    );

    // A board that is no board at all is reported with its name.
    let broken = file("other-broken.txt", "+---+\n");
    let broken = broken.to_str().expect("the path is text");
    let message = failure(&["hint", puzzle, "--board", broken], "");
    assert!(
        message.starts_with(&format!("guchopa: {broken}: line 1, column 1: ")),
        "{message}"
    );
    let message = failure(&["hint", puzzle, "--board", "-"], "");
    assert_eq!(
        message,
        "guchopa: standard input: line 1, column 1: the text holds no puzzle\n"
    );
}

#[test]
fn hint_reads_one_file_from_standard_input_at_most() {
    let message = |one: &str, other: &str| {
        format!("guchopa: {one} and {other} cannot both come from standard input\n")
    };
    let board = message("the puzzle", "the board");
    assert_eq!(failure(&["hint", "--board", "-"], SEED_1), board);
    assert_eq!(failure(&["hint", "-", "--board", "-"], SEED_1), board);
    let notes = message("the puzzle", "the notes");
    assert_eq!(failure(&["hint", "--notes", "-"], THREE_HANDS), notes);
    let puzzle = file("one-input.txt", THREE_HANDS);
    let puzzle = puzzle.to_str().expect("the path is text");
    assert_eq!(
        failure(
            &["hint", puzzle, "--notes", "-", "--board", "-"],
            THREE_HANDS
        ),
        message("the board", "the notes")
    );
}

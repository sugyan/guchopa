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

/// A puzzle of the three-hand game with one solution. The program does not
/// serve that game yet.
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
    assert_eq!(output(&args, ""), SEED_1);
    // The default style and format, spelled out.
    let args = [
        "generate", "--size", "6", "--seed", "1", "--style", "mixed", "--format", "text",
    ];
    assert_eq!(output(&args, ""), SEED_1);
}

#[test]
fn a_generated_puzzle_can_be_piped_into_solve() {
    let puzzle = output(&["generate", "--size", "6", "--seed", "1"], "");
    assert_eq!(output(&["solve"], &puzzle), SEED_1_SOLUTION);
    assert_eq!(output(&["solve", "-"], &puzzle), SEED_1_SOLUTION);
    assert_eq!(output(&["solve", "--count", "2"], &puzzle), "1\n");
}

#[test]
fn every_size_and_style_gives_a_puzzle_with_one_solution() {
    for size in ["4", "6", "8"] {
        for style in ["mixed", "sign-heavy", "classic"] {
            let args = ["generate", "--size", size, "--seed", "7", "--style", style];
            let text = output(&args, "");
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
    let seed = run
        .stderr
        .strip_prefix("seed: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("a line with the seed: {:?}", run.stderr));
    assert!(seed.parse::<u64>().is_ok(), "{seed}");
    // The announced seed gives the same puzzle again.
    let again = output(&["generate", "--size", "4", "--seed", seed], "");
    assert_eq!(again, run.stdout);
}

#[test]
fn generate_refuses_sizes_that_are_not_offered() {
    for size in ["0", "2", "5", "10", "16", "255"] {
        // No seed is announced for a puzzle that is not made.
        assert_eq!(
            failure(&["generate", "--size", size], ""),
            format!(
                "guchopa: puzzles of size {size} with 2 hands are not offered \
                 (offered sizes: 4, 6, 8)\n"
            )
        );
    }
}

#[test]
fn a_malformed_command_line_is_a_usage_error() {
    let cases: [&[&str]; 9] = [
        &[],
        &["generate"],
        &["generate", "--size", "six"],
        &["generate", "--size", "256"],
        &["generate", "--size", "6", "--seed", "-1"],
        &["generate", "--size", "6", "--seed", "18446744073709551616"],
        &["generate", "--size", "6", "--style", "easy"],
        &["generate", "--size", "6", "--format", "xml"],
        &["solve", "--count", "0"],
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
fn solve_refuses_the_three_hand_game() {
    let refusal = "guchopa: puzzles with 3 hands are not supported yet\n";
    assert_eq!(failure(&["solve"], THREE_HANDS), refusal);
    assert_eq!(failure(&["solve", "--count", "9"], THREE_HANDS), refusal);
    let path = file("three-hands.txt", THREE_HANDS);
    let path = path.to_str().expect("the path is text");
    assert_eq!(failure(&["solve", path], ""), refusal);
    // A text that is no puzzle of that game either is reported as such.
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
    assert!(
        help.contains("generate") && help.contains("solve"),
        "{help}"
    );
}

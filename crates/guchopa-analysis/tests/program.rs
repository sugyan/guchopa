//! Runs the `guchopa-analysis` program and checks what it prints and how it
//! exits.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_generator::{
    GameRng, GeneratorParams, Style, capabilities, generate_seeded, reduce, sample_solution,
    supported_sizes,
};
use guchopa_solver::logic::{Difficulty, LogicSolver, Reason, Technique, chain_length, deductions};

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

/// The rules of the three-hand game.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// Runs the program with `arguments` and with `input` as its standard
/// input.
fn run(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_guchopa-analysis"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // A program that refuses its arguments does not read its input.
    let _ = child
        .stdin
        .take()
        .expect("standard input is a pipe")
        .write_all(input.as_bytes());
    child.wait_with_output().expect("the program ends")
}

/// What the program prints with `arguments`, which it has to accept.
fn printed(arguments: &[&str]) -> String {
    let output = run(arguments, "");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{arguments:?}: {errors}");
    String::from_utf8(output.stdout).expect("the report is text")
}

/// What the program says when it refuses `arguments` or `input`.
fn refused(arguments: &[&str], input: &str) -> String {
    let output = run(arguments, input);
    assert!(!output.status.success(), "{arguments:?}");
    assert!(output.stdout.is_empty(), "{arguments:?}");
    String::from_utf8(output.stderr).expect("the message is text")
}

/// A path for a file of the test with the given name.
fn scratch(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// A section of a report: its heading and its tables, each a list of rows
/// with the header first and without the line below it.
struct Section {
    heading: String,
    tables: Vec<Vec<Vec<String>>>,
}

/// Takes a report apart, and checks on the way that every table is one:
/// the line below its header is there, and every row has as many cells.
fn sections(report: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut table: Vec<Vec<String>> = Vec::new();
    for line in report.lines().chain([""]) {
        if let Some(row) = line.strip_prefix("| ") {
            let row = row.strip_suffix(" |").expect("a row ends like it starts");
            let cells = row.split(" | ").map(|cell| String::from(cell.trim()));
            table.push(cells.collect());
            continue;
        }
        if !table.is_empty() {
            let width = table[0].len();
            assert!(table.iter().all(|row| row.len() == width), "{table:#?}");
            assert!(table.iter().flatten().all(|cell| !cell.is_empty()));
            let rule = table.remove(1);
            assert!(
                rule.iter()
                    .all(|cell| cell.trim_end_matches(':').chars().all(|c| c == '-'))
            );
            assert!(table.len() > 1, "a table has at least one row: {table:?}");
            let section = sections.last_mut().expect("a table has a heading");
            section.tables.push(std::mem::take(&mut table));
        }
        if let Some(heading) = line.strip_prefix("### ") {
            sections.push(Section {
                heading: String::from(heading),
                tables: Vec::new(),
            });
        }
    }
    sections
}

/// The numbers of rows of the tables of a section, without the header.
fn rows(section: &Section) -> Vec<usize> {
    section.tables.iter().map(|table| table.len() - 1).collect()
}

/// The cells of the column of a table with the given name, the first one if
/// there are several, in the rows whose cells fit `chosen`.
fn column(table: &[Vec<String>], name: &str, chosen: impl Fn(&[String]) -> bool) -> Vec<String> {
    let index = table[0].iter().position(|column| column == name);
    let index = index.unwrap_or_else(|| panic!("no column {name}: {:?}", table[0]));
    let rows = table[1..].iter().filter(|row| chosen(row));
    rows.map(|row| row[index].clone()).collect()
}

/// Checks that the quick report has the same bytes on one thread and on
/// four, and on a second run.
fn same_on_every_run(arguments: &[&str]) {
    let run = |threads: &str| {
        let report = ["report", "--quick", "--threads", threads];
        printed(&[&report[..], arguments].concat())
    };
    let report = run("4");
    for threads in ["1", "4"] {
        let again = run(threads);
        assert!(report == again, "{threads} threads:\n{report}\n{again}");
    }
}

#[test]
fn the_report_does_not_depend_on_the_number_of_threads() {
    same_on_every_run(&["--sizes", "4,6"]);
}

#[test]
#[ignore = "draws many boards of 8x8: a minute without optimisation, seconds in release mode"]
fn the_report_on_every_size_does_not_depend_on_the_number_of_threads() {
    same_on_every_run(&[]);
}

#[test]
fn the_report_on_three_hands_does_not_depend_on_the_number_of_threads() {
    let few = "--hands 3 --sizes 6 --minimal 2 --attempts 1 --puzzles 1 --played 1";
    same_on_every_run(&few.split(' ').collect::<Vec<_>>());
}

#[test]
#[ignore = "draws many boards of 9x9: a minute without optimisation, seconds in release mode"]
fn the_report_on_every_size_of_three_hands_does_not_depend_on_the_number_of_threads() {
    same_on_every_run(&["--hands", "3"]);
}

/// How many of the difficulties that the generator lists in a game are
/// among some.
fn listed(rules: Rules, chosen: impl Fn(Difficulty) -> bool) -> usize {
    let table = capabilities().iter().filter(|entry| entry.rules == rules);
    let difficulties = table.flat_map(|entry| entry.difficulties);
    difficulties
        .filter(|&&difficulty| chosen(difficulty))
        .count()
}

/// Checks that the attempts under other limits are those of the table on the
/// yield where the limits are those of today. `limits` are the tables on the
/// limits of an attempt: one on the lists of each of the difficulties `lists`,
/// one on the number of what-ifs and one on their length. The report has as
/// many attempts as puzzles.
fn check_the_limits_of_today(
    limits: &[Vec<Vec<String>>],
    lists: &[Difficulty],
    yields: &[Vec<String>],
) {
    let listed = yields[0].iter().position(|column| column == "Listed");
    let listed = listed.expect("the yield tells what the table lists");
    let reached = |difficulty: Difficulty| {
        let is_listed = |row: &[String]| row[2] == difficulty.name() && row[listed] == "yes";
        column(yields, "Reached", is_listed)
    };
    let (rest, [few, short]) = limits.split_at(lists.len()) else {
        panic!("a table for each difficulty and two on what-ifs");
    };
    for (table, &difficulty) in rest.iter().zip(lists) {
        let as_they_are = column(table, "Reached", |row| row[2] == "as they are");
        assert_eq!(as_they_are, reached(difficulty), "{difficulty}");
    }
    // The two tables on what-ifs have the line without a limit in common.
    let without = |row: &[String]| row[2] == "any number of any length";
    assert_eq!(column(few, "Reached", without), reached(Difficulty::Master));
    assert_eq!(column(short, "Any", |_| true), reached(Difficulty::Master));
}

/// The columns of a table of what-ifs by their number, and those of one by
/// their length.
const NUMBERS: [&str; 6] = ["1", "2", "3", "4–6", "7–12", "13 and more"];
const LENGTHS: [&str; 6] = ["1–4", "5–8", "9–12", "13–20", "21–40", "41 and more"];

/// The number in a cell, without the sign of a share.
fn number(cell: &str) -> f64 {
    let number = cell.trim_end_matches(" %").parse();
    number.unwrap_or_else(|_| panic!("no number: {cell}"))
}

/// Checks that a table on what-ifs has `columns` one after the other and that
/// they leave none out: in every row that has numbers, their sum is what
/// `whole` tells.
fn check_the_sums(table: &[Vec<String>], columns: &[&str], whole: impl Fn(&[String]) -> f64) {
    let start = table[0].iter().position(|name| name == columns[0]);
    let start = start.unwrap_or_else(|| panic!("no column {}: {:?}", columns[0], table[0]));
    let place = start..start + columns.len();
    assert_eq!(table[0][place.clone()], *columns);
    for row in table[1..].iter().filter(|row| row[start] != "–") {
        let sum: f64 = row[place.clone()].iter().map(|cell| number(cell)).sum();
        // A share is rounded to one decimal.
        assert!((sum - whole(row)).abs() < 0.5, "{row:?}");
    }
}

/// Checks the columns of the tables on what-ifs: `chains` on their length in
/// the minimal puzzles, `limits` on their number under a limit, and the first
/// two of the section `what_ifs`.
fn check_the_what_ifs(chains: &[Vec<String>], limits: &[Vec<String>], what_ifs: &Section) {
    let [lengths, numbers, ..] = &what_ifs.tables[..] else {
        panic!("two tables on every request");
    };
    for table in [chains, lengths] {
        let steps = table[0].iter().position(|name| name == "Steps");
        let steps = steps.expect("the table counts the steps");
        check_the_sums(table, &LENGTHS, |row| number(&row[steps]));
    }
    check_the_sums(limits, &NUMBERS, |_| 100.0);
    let with_none = [&["None"], &NUMBERS[..]].concat();
    check_the_sums(numbers, &with_none, |_| 100.0);

    // The puzzles of a line keep to the limit that its name tells.
    let most = column(limits, "Most", |_| true);
    let mut limited = 0;
    for (name, most) in column(limits, "What-ifs", |_| true).iter().zip(&most) {
        let limit = name.strip_prefix("at most ");
        let limit = limit.and_then(|limit| limit.split(' ').next());
        if let Some(limit) = limit.filter(|_| most != "–") {
            assert!(number(most) <= number(limit), "{name}: {most}");
            limited += 1;
        }
    }
    assert!(limited > 0);
}

#[test]
fn the_quick_report_on_three_hands_has_every_table() {
    // As many attempts as puzzles, so that the tables on other limits are
    // about the attempts of the table on the yield.
    let arguments = "report --hands 3 --times --minimal 2,1 --attempts 3,1 --puzzles 3,1 \
                     --played 2,1 --timed 1 --orders 2";
    let report = printed(&arguments.split(' ').collect::<Vec<_>>());
    assert!(report.starts_with("The tables below are about the three-hand game."));
    assert!(report.contains(&format!("-- {arguments}\n")), "{report}");
    let sections = sections(&report);
    let headings: Vec<&str> = sections.iter().map(|part| part.heading.as_str()).collect();
    assert_eq!(
        headings,
        [
            "The ladder",
            "Minimal puzzles",
            "Ratings under other limits",
            "Yield of every difficulty",
            "Use of the techniques",
            "What-ifs",
            "Comfort",
            "Texture",
            "Hints",
            "Times",
        ]
    );
    let [
        ladder,
        minimal,
        limits,
        yields,
        techniques,
        what_ifs,
        comfort,
        texture,
        hints,
        times,
    ] = &sections[..]
    else {
        panic!("ten sections");
    };

    // The rows follow from what the generator offers of the game.
    let sizes = supported_sizes(THREE).len();
    let table = capabilities().iter().filter(|entry| entry.rules == THREE);
    let lines = table.count();
    let [easy, medium, hard, expert, master] =
        Difficulty::ALL.map(|tier| listed(THREE, |difficulty| difficulty == tier));
    let rungs = Technique::THREE_HAND_LADDER.len();
    let followed = Technique::THREE_HAND_LADDER.into_iter();
    let followed = followed.filter(|technique| technique.is_followed()).count();
    assert_eq!(rows(ladder), [rungs]);
    assert_eq!(rows(minimal), [3 * sizes]);
    assert_eq!(
        rows(limits)[1..],
        [3 * sizes, 9 * hard, 6 * expert, 7 * master, master]
    );
    assert_eq!(rows(yields), [15 * sizes]);
    let mut expected = vec![rungs; sizes];
    expected.extend([easy, hard, hard]);
    assert_eq!(rows(techniques), expected);
    // A request without a difficulty is made under the cap master where the
    // line has it.
    let may_try = 2 * master;
    assert_eq!(
        rows(what_ifs),
        [
            may_try,
            may_try,
            may_try,
            LENGTHS.len(),
            followed,
            4 * sizes
        ]
    );
    check_the_what_ifs(&limits.tables[1], &limits.tables[4], what_ifs);
    let played = 2 * (easy + medium + hard);
    assert_eq!(rows(comfort), [played, played, 2 * lines]);
    assert_eq!(rows(texture), [lines + listed(THREE, |_| true)]);
    assert_eq!(rows(hints), [hard + expert + master, 3 * (expert + master)]);
    assert_eq!(rows(times)[0], 15 * sizes);

    // Every combination that the generator offers is marked as listed.
    let every = |_: &[String]| true;
    for table in [&yields.tables[0], &times.tables[0]] {
        let marked = column(table, "Listed", |row| row.contains(&String::from("yes")));
        let marked = marked.iter().filter(|&answer| answer == "yes").count();
        assert_eq!(marked, listed(THREE, |_| true));
    }

    check_the_limits_of_today(
        &limits.tables[2..],
        &[Difficulty::Hard, Difficulty::Expert],
        &yields.tables[0],
    );

    // With comfort, the givens of a puzzle open three cells or more, also
    // those of a hard one.
    let least = column(&comfort.tables[0], "Least", |row| row[3] == "with");
    assert_eq!(least.len(), easy + medium + hard);
    for least in least {
        assert!(least.parse::<u32>().expect("a number") >= 3, "{least}");
    }

    // The hints of the solver never leave the way of the rating.
    let on_the_path = column(&hints.tables[0], "Notes: as rated", every);
    assert!(on_the_path.iter().all(|share| share == "100.0 %"));
    let above = column(&hints.tables[0], "Notes: above", every);
    assert!(above.iter().all(|games| games == "0"), "{above:?}");
    // On a master puzzle no hint can be above the rating.
    let is_master = |row: &[String]| row[2] == "master";
    for (table, name) in hints.tables.iter().zip(["Cells: above", "Above"]) {
        let above = column(table, name, is_master);
        assert!(!above.is_empty(), "{name}");
        assert!(above.iter().all(|games| games == "0"), "{name}: {above:?}");
    }

    // And no game with entries of the player ends on a board without a hint.
    let stuck = column(&hints.tables[1], "Stuck", every);
    assert!(stuck.iter().all(|games| games == "0"), "{stuck:?}");

    // The rule is asked about every difficulty of the sizes that are offered.
    let verdicts = column(&times.tables[0], "The rule", every);
    assert!(verdicts.iter().all(|verdict| verdict != "held back"));
    assert!(report.contains("at most 400 ms on average"));

    // Nothing in the report speaks of the other game: no technique that
    // only the two-hand game has, and none of its limits.
    for technique in Technique::LADDER {
        if !Technique::THREE_HAND_LADDER.contains(&technique) {
            assert!(!report.contains(technique.name()), "{technique}");
        }
    }
    for words in ["two-hand", "two hands", "2 hands", "4x4", "8x8"] {
        assert!(!report.contains(words), "{words}");
    }
}

#[test]
fn a_column_on_the_techniques_names_the_style_when_only_one_has_the_difficulty() {
    let columns = |arguments: &str| {
        let arguments = format!("report techniques --puzzles 1 {arguments}");
        let report = printed(&arguments.split(' ').collect::<Vec<_>>());
        let told = report.contains("only one of the two has");
        let sections = sections(&report);
        (sections[0].tables[0][0][2..].to_vec(), told)
    };
    // With many signs a puzzle of 4x4 can need a what-if, and with mixed
    // clues hardly any does.
    let (names, told) = columns("--sizes 4");
    let of_4x4 = [
        "easy",
        "medium",
        "expert",
        "sign-heavy master",
        "classic easy",
    ];
    assert_eq!(names, of_4x4);
    assert!(told);
    let (names, told) = columns("--sizes 6 --hands 3");
    assert_eq!(names, ["easy", "medium", "hard", "master", "classic easy"]);
    assert!(!told);
}

#[test]
fn the_parts_on_offered_puzzles_leave_out_a_size_that_is_not_offered() {
    let arguments = "report yield techniques what-if comfort texture hints --hands 3 --sizes 12 \
                     --styles classic --attempts 1";
    let report = printed(&arguments.split_whitespace().collect::<Vec<_>>());
    let sections = sections(&report);
    let tables: Vec<usize> = sections.iter().map(|part| part.tables.len()).collect();
    assert_eq!(tables, [1, 0, 0, 0, 0, 0]);
    let none = "The generator offers none of the sizes and the styles.";
    assert!(report.matches(none).count() >= 5, "{report}");
}

#[test]
fn the_games_from_the_filled_cells_that_end_without_a_hint_are_in_the_last_column() {
    // With hints that start from the filled cells alone, the games on two of
    // the three master puzzles end so.
    let arguments = "report hints --hands 3 --sizes 9 --styles sign-heavy --first-seed 333 \
                     --puzzles 3 --played 1 --orders 1";
    let report = printed(&arguments.split_whitespace().collect::<Vec<_>>());
    let sections = sections(&report);
    let games = &sections[0].tables[0];
    let last = games[0].last().map(String::as_str);
    assert_eq!(last, Some("Cells: stuck"));
    let every = |_: &[String]| true;
    let lines = column(games, "Difficulty", every);
    assert_eq!(lines, ["hard", "expert", "master"]);
    assert_eq!(column(games, "Cells: stuck", every), ["0", "0", "2"]);
}

#[test]
fn the_games_with_a_hint_of_last_resort_have_a_column_of_their_own() {
    // One of the three games on this puzzle has a hint of last resort.
    let arguments = "report hints --hands 3 --sizes 9 --styles sign-heavy --first-seed 213 \
                     --puzzles 1 --played 1 --orders 1";
    let report = printed(&arguments.split_whitespace().collect::<Vec<_>>());
    let sections = sections(&report);
    let games = &sections[0].tables[1];
    let on_master = |name| column(games, name, |row| row[2] == "master");
    assert_eq!(on_master("Entries"), ["5 %", "15 %", "30 %"]);
    assert_eq!(on_master("Last resort"), ["1", "0", "0"]);
    assert_eq!(on_master("Stuck"), ["0", "0", "0"]);
}

#[test]
fn the_two_hand_game_has_no_part_on_hints() {
    // Without `--quick`: the parts are looked at before the work starts.
    let message = refused(&["report", "hints"], "");
    let start = "guchopa-analysis: the part hints is not made with 2 hands; the parts are ladder";
    assert!(message.starts_with(start), "{message}");
}

#[test]
fn a_report_on_two_hands_is_the_same_when_the_game_is_named() {
    let arguments = ["report", "yield", "--quick", "--sizes", "4"];
    let named = printed(&[&arguments[..], &["--hands", "2"]].concat());
    assert_eq!(named, printed(&arguments));
}

#[test]
fn the_quick_report_has_every_table() {
    let report = printed(&["report", "--quick"]);
    assert!(report.contains("report --quick\n"), "the command is told");
    let sections = sections(&report);
    let headings: Vec<&str> = sections.iter().map(|part| part.heading.as_str()).collect();
    assert_eq!(
        headings,
        [
            "The ladder",
            "Minimal puzzles",
            "Ratings under other limits",
            "Yield of every difficulty",
            "Use of the techniques",
            "What-ifs",
            "Comfort",
            "Texture",
        ]
    );

    // The rows follow from what the generator offers of the two-hand game.
    let sizes = supported_sizes(TWO).len();
    let table = capabilities().iter().filter(|entry| entry.rules == TWO);
    let lines = table.count();
    let listed = |chosen: &dyn Fn(Difficulty) -> bool| listed(TWO, chosen);
    let [expert, master] = [Difficulty::Expert, Difficulty::Master]
        .map(|tier| listed(&|difficulty| difficulty == tier));
    let [
        ladder,
        minimal,
        limits,
        yields,
        techniques,
        what_ifs,
        comfort,
        texture,
    ] = &sections[..]
    else {
        panic!("eight sections");
    };
    assert_eq!(rows(ladder), [Technique::LADDER.len()]);
    assert_eq!(rows(minimal), [3 * sizes]);
    assert_eq!(rows(limits)[0] % sizes, 0);
    assert_eq!(
        rows(limits)[1..],
        [3 * sizes, 5 * expert, 7 * master, master]
    );
    assert_eq!(rows(yields), [15 * sizes]);
    assert_eq!(rows(techniques), vec![Technique::LADDER.len(); sizes]);
    let may_try = lines + master;
    let followed = Technique::LADDER.into_iter();
    let followed = followed.filter(|technique| technique.is_followed()).count();
    assert_eq!(
        rows(what_ifs),
        [may_try, may_try, may_try, LENGTHS.len(), followed]
    );
    check_the_what_ifs(&limits.tables[1], &limits.tables[3], what_ifs);
    let low = 2 * listed(&|difficulty| difficulty <= Difficulty::Medium);
    // The third table is about the easy and the medium puzzles that were
    // made without a difficulty.
    assert_eq!(rows(comfort), [low, low, 2 * lines]);
    assert_eq!(rows(texture), [lines + listed(&|_| true)]);

    // Every combination that the generator offers is marked as listed.
    let marked = yields.tables[0][1..]
        .iter()
        .filter(|row| row[row.len() - 3] == "yes");
    assert_eq!(marked.count(), listed(&|_| true));
}

#[test]
fn the_limits_of_today_give_the_yield_of_the_two_hand_game() {
    // As many attempts as puzzles, so that the tables are about the same ones,
    // and enough of them that the difficulties differ in what they reach.
    let arguments = "report limits yield --sizes 4,6 --minimal 1 --attempts 20 --puzzles 20";
    let report = printed(&arguments.split(' ').collect::<Vec<_>>());
    let sections = sections(&report);
    let [limits, yields] = &sections[..] else {
        panic!("two sections");
    };
    check_the_limits_of_today(
        &limits.tables[2..],
        &[Difficulty::Expert],
        &yields.tables[0],
    );
}

#[test]
fn the_times_of_a_size_that_is_held_back_ask_for_no_listing() {
    let arguments = "report times --hands 3 --sizes 12 --styles classic --attempts 1 --timed 1";
    let report = printed(&arguments.split(' ').collect::<Vec<_>>());
    let sections = sections(&report);
    let [times] = &sections[..] else {
        panic!("one section");
    };
    let verdicts = column(&times.tables[0], "The rule", |_| true);
    assert_eq!(verdicts, ["held back"; 5]);
    let listed = column(&times.tables[0], "Listed", |_| true);
    assert_eq!(listed, ["no"; 5]);
    assert!(report.contains("contradicts the capability table on no line"));
}

#[test]
fn the_times_come_last_and_change_nothing_else() {
    let arguments = ["report", "--quick", "--sizes", "4"];
    let plain = printed(&arguments);
    let timed = printed(&[&arguments[..], &["--times"]].concat());
    let body = |report: &str| {
        let start = report.find("### ").expect("a report has a heading");
        String::from(&report[start..])
    };
    let timed = body(&timed);
    let start = timed.find("\n### Times").expect("the times are there");
    assert_eq!(timed[..start], body(&plain));

    let sections = sections(&timed);
    let times = sections.last().expect("the section is there");
    assert_eq!(rows(times)[0], 15);
    assert_eq!(rows(times).len(), 2);
}

#[test]
fn a_part_of_the_report_is_what_the_whole_report_has() {
    let whole = printed(&["report", "--quick", "--sizes", "4,6"]);
    let part = printed(&["report", "texture", "ladder", "--quick", "--sizes", "4,6"]);
    let parts: Vec<&str> = part.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), 2);
    assert!(parts[0].starts_with("The ladder\n"));
    assert!(parts[1].starts_with("Texture\n"));
    for part in parts {
        assert!(whole.contains(part.trim_end()), "{part}");
    }
}

#[test]
fn the_report_goes_between_the_markers_of_its_game_in_a_document() {
    let path = scratch("report-document.md");
    let name = path.to_str().expect("the path is text");
    let document = |two: &str, three: &str| {
        format!(
            "# Record\n\nBefore.\n\n\
             <!-- guchopa-analysis report: begin -->\n{two}<!-- guchopa-analysis report: end -->\n\n\
             Between.\n\n\
             <!-- guchopa-analysis report --hands 3: begin -->\n{three}\
             <!-- guchopa-analysis report --hands 3: end -->\n\nAfter.\n"
        )
    };
    fs::write(&path, document("old\n", "old\n")).expect("the file can be written");
    let two = "report --quick --sizes 4";
    let three = "report --hands 3 --sizes 6 --styles classic --minimal 1 --attempts 1 --puzzles 1 \
                 --played 1";
    let [two, three] = [two, three].map(|text| text.split_whitespace().collect::<Vec<&str>>());
    let part = |arguments: &[&str]| format!("\n{}\n", printed(arguments));
    let parts = [part(&two), part(&three)];
    for (arguments, expected) in [
        (&three, document("old\n", &parts[1])),
        (&two, document(&parts[0], &parts[1])),
        (&three, document(&parts[0], &parts[1])),
    ] {
        let printed = printed(&[&arguments[..], &["--write", name]].concat());
        assert_eq!(printed, "");
        let written = fs::read_to_string(&path).expect("the file is there");
        assert_eq!(written, expected);
    }
    fs::remove_file(&path).expect("the file can be removed");
}

#[test]
fn a_document_without_markers_is_left_alone() {
    let path = scratch("report-without-markers.md");
    let name = path.to_str().expect("the path is text");
    fs::write(&path, "# Record\n").expect("the file can be written");
    // Without `--quick`: the document is looked at before the work starts.
    for hands in ["2", "3"] {
        let message = refused(&["report", "--hands", hands, "--write", name], "");
        assert!(message.contains("there is no line"), "{message}");
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "# Record\n");
    fs::remove_file(&path).expect("the file can be removed");

    let message = refused(&["report", "--write", name], "");
    assert!(message.starts_with("guchopa-analysis: "), "{message}");
}

#[test]
fn wrong_arguments_are_refused_with_what_is_right() {
    let message = refused(&["report", "yields"], "");
    assert!(
        message.contains("the parts are ladder, minimal"),
        "{message}"
    );
    // What is no size of any game gets the sizes of both, and a size of the
    // other game those of this one.
    for sizes in ["5", "abc", "300", "4,x"] {
        let message = refused(&["report", "--sizes", sizes], "");
        assert!(message.contains("the sizes are 4, 6, 8"), "{message}");
        assert!(message.contains("6, 9 and 12 with 3 hands"), "{message}");
    }
    let message = refused(&["report", "--sizes", "9"], "");
    let sizes = "the sizes are 4, 6, 8, 10, 12, 14 and 16 with 2 hands\n";
    assert_eq!(message, format!("guchopa-analysis: {sizes}"));
    let message = refused(&["report", "--hands", "3", "--sizes", "8"], "");
    let sizes = "the sizes are 6, 9 and 12 with 3 hands\n";
    assert_eq!(message, format!("guchopa-analysis: {sizes}"));
    let message = refused(&["report", "--hands", "4"], "");
    assert!(
        message.contains("the games have 2 and 3 hands"),
        "{message}"
    );
    let message = refused(&["report", "--styles", "plain"], "");
    assert!(message.contains("the styles are mixed"), "{message}");
    let message = refused(&["report", "--attempts", "0"], "");
    assert!(message.contains("at least one puzzle"), "{message}");
    refused(&["report", "--threads", "0"], "");
    refused(&["report", "yield", "--write", "file.md"], "");
}

/// The puzzle of a seed, with the given size and difficulty.
fn puzzle(rules: Rules, size: u8, seed: u64, difficulty: Difficulty) -> Puzzle {
    let params = GeneratorParams {
        difficulty: Some(difficulty),
        ..GeneratorParams::new(rules, size)
    };
    generate_seeded(seed, &params)
        .expect("the request is offered")
        .puzzle
}

#[test]
fn a_puzzle_is_described_with_every_chain() {
    let (mut one_more, mut plain) = (0, 0);
    for (rules, seed, difficulty) in [
        (TWO, 1, Difficulty::Easy),
        (TWO, 1, Difficulty::Expert),
        (TWO, 1, Difficulty::Master),
        (TWO, 2, Difficulty::Master),
        (THREE, 1, Difficulty::Easy),
        (THREE, 1, Difficulty::Hard),
        (THREE, 2, Difficulty::Master),
        (THREE, 9, Difficulty::Master),
    ] {
        let puzzle = puzzle(rules, 6, seed, difficulty);
        let output = run(&["puzzle"], &puzzle.to_string());
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).expect("the description is text");

        let result = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .expect("the solver knows both games");
        let row = text.lines().nth(2).expect("the first table has a row");
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let givens = puzzle.givens().count().to_string();
        let signs = puzzle.signs().count().to_string();
        let steps = result.steps.len().to_string();
        assert_eq!(
            cells[1..6],
            ["6x6", difficulty.name(), &givens, &signs, &steps]
        );

        let chains: Vec<(usize, usize)> = result
            .steps
            .iter()
            .filter_map(|step| match &step.reason {
                Reason::WhatIf {
                    chain,
                    contradiction,
                    ..
                } => {
                    let count = deductions(chain).count();
                    Some((count, chain_length(chain, contradiction)))
                }
                _ => None,
            })
            .collect();
        let told: Vec<&str> = text.split("\nStep ").skip(1).collect();
        assert_eq!(told.len(), chains.len(), "{text}");
        assert_eq!(told.is_empty(), difficulty < Difficulty::Master);
        for (told, (count, length)) in told.iter().zip(chains) {
            assert!(
                told.contains(&format!("fails after {count} deduction")),
                "{told}"
            );
            let lines = told.lines().filter(|line| line.starts_with("- round"));
            assert_eq!(lines.count(), count, "{told}");
            assert_eq!(told.matches("- contradiction: ").count(), 1, "{told}");
            // The length is told where it is another number.
            let is_told = told.contains(&format!("counts one more: the length is {length}."));
            assert_eq!(is_told, length > count, "{told}");
            // With three hands the assumed hand is ruled out.
            assert_eq!(told.contains("!="), rules == THREE, "{told}");
            if length > count {
                one_more += 1;
            } else {
                plain += u32::from(rules == THREE);
            }
        }
    }
    assert!(one_more > 0 && plain > 0, "{one_more}, {plain}");
}

#[test]
fn the_examples_of_the_readme_are_what_the_program_prints() {
    let readme = include_str!("../README.md");
    let two = puzzle(TWO, 6, 3, Difficulty::Master).to_string();
    assert!(readme.contains(&two), "{two}");
    let output = run(&["puzzle"], &two);
    let text = String::from_utf8(output.stdout).expect("the description is text");
    assert!(readme.contains(&text), "{text}");

    // The second example is told without its tables.
    let three = puzzle(THREE, 6, 9, Difficulty::Master).to_string();
    assert!(readme.contains(&three), "{three}");
    let output = run(&["puzzle"], &three);
    let text = String::from_utf8(output.stdout).expect("the description is text");
    let steps = text.find("Step ").expect("the puzzle needs a what-if");
    assert!(readme.contains(&text[steps..]), "{text}");
}

#[test]
fn a_puzzle_is_read_from_a_file_or_from_standard_input() {
    let puzzle = puzzle(TWO, 6, 3, Difficulty::Expert).to_string();
    let path = scratch("one-puzzle.txt");
    fs::write(&path, &puzzle).expect("the file can be written");
    let name = path.to_str().expect("the path is text");
    let from_file = printed(&["puzzle", name]);
    assert_eq!(run(&["puzzle", "-"], &puzzle).stdout, from_file.as_bytes());
    assert_eq!(run(&["puzzle"], &puzzle).stdout, from_file.as_bytes());
    fs::remove_file(&path).expect("the file can be removed");
}

#[test]
fn what_is_no_puzzle_with_one_solution_is_refused() {
    let message = refused(&["puzzle"], "no puzzle");
    assert!(
        message.starts_with("guchopa-analysis: standard input: "),
        "{message}"
    );
    let board = |first: &str| {
        let row = "| . . . . |\n";
        let gap = "|         |\n";
        format!("+---------+\n{first}{gap}{row}{gap}{row}{gap}{row}+---------+\n")
    };
    let message = refused(&["puzzle"], &board("| . . . . |\n"));
    assert!(message.contains("more than one solution"), "{message}");
    let message = refused(&["puzzle"], &board("| R=.=. . |\n"));
    assert!(message.contains("no solution"), "{message}");
}

#[test]
fn a_puzzle_of_three_hands_beyond_the_techniques_is_described_as_far_as_they_go() {
    // The generator makes no such puzzle, but the removal without the logic
    // solver does.
    let solver = LogicSolver::default();
    let unrated = (0..40).find_map(|seed| {
        let mut rng = GameRng::new(seed);
        let solution = sample_solution(&mut rng, THREE, 6).expect("the size is sampled");
        let puzzle = reduce(&mut rng, &solution, Style::SignHeavy);
        let result = solver.solve_with_difficulty(&puzzle);
        let result = result.expect("the solver knows both games");
        match result.difficulty {
            None => Some((puzzle, result.steps.len())),
            Some(_) => None,
        }
    });
    let (puzzle, steps) = unrated.expect("many such puzzles are unrated");
    let output = run(&["puzzle"], &puzzle.to_string());
    let text = String::from_utf8(output.stdout).expect("the description is text");
    let row = text.lines().nth(2).expect("the first table has a row");
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    assert_eq!((cells[2], cells[5]), ("unrated", &*steps.to_string()));
}

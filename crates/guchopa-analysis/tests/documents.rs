//! Holds the documents in `docs/` to the engine: the examples are read out
//! of the Markdown files, so a document that is wrong fails here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use guchopa_core::{
    Board, Cell, Edge, Grid, Hand, HandSet, Hands, Line, Puzzle, Rules, violations,
};
use guchopa_generator::{
    GENERATOR_VERSION, GeneratorParams, Style, capabilities, generate_seeded, supported_sizes,
};
use guchopa_solver::logic::{
    Action, Contradiction, Difficulty, Excluded, Exclusion, Hint, Link, LogicConfig, LogicSolver,
    Marks, Reason, Step, Technique, chain_length, deductions,
};
use guchopa_solver::{ExactSolver, Uniqueness};

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

/// The rules of the three-hand game.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The root of the repository.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of a file of the repository.
fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The text of a document in `docs/`.
fn document(name: &str) -> String {
    text(&root().join("docs").join(name))
}

/// The lines of a document with the word whether they are inside a fenced
/// block. The fences themselves are left out.
fn lines(document: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut inside = false;
    document.lines().filter_map(move |line| {
        if line.starts_with("```") {
            inside = !inside;
            return None;
        }
        Some((inside, line))
    })
}

/// The lines of every block of a document that is fenced as `text`.
fn blocks(document: &str) -> Vec<Vec<&str>> {
    let mut blocks = document.split("\n```text\n");
    blocks.next();
    blocks
        .map(|rest| {
            let (block, _) = rest.split_once("\n```\n").expect("a fence ends the block");
            block.lines().collect()
        })
        .collect()
}

/// The puzzle that the lines of a board draw.
fn board(lines: &[&str]) -> Puzzle {
    let drawn = lines.join("\n");
    drawn
        .parse()
        .unwrap_or_else(|error| panic!("{error}:\n{drawn}"))
}

/// The puzzle that a block draws, and the lines below the board.
fn board_and_lines<'a>(block: &'a [&'a str]) -> (Puzzle, &'a [&'a str]) {
    let end = block.iter().rposition(|line| line.starts_with('+'));
    let (drawn, below) = block.split_at(end.expect("a board has a lower edge") + 1);
    (board(drawn), below)
}

/// The puzzle with one more hand on its board.
fn with(puzzle: &Puzzle, cell: Cell, hand: Hand) -> Puzzle {
    let mut givens = puzzle.givens().clone();
    givens.set(cell, Some(hand));
    Puzzle::new(puzzle.rules(), givens, puzzle.signs().clone()).expect("the hand is in the game")
}

/// Fills the empty cells from the `from`th cell on in every way that breaks
/// no rule on the way, until `limit` full boards are found, and returns how
/// many there are. It knows nothing about the game but [`violations`].
fn fillings(puzzle: &Puzzle, cells: &mut Grid, from: usize, limit: usize) -> usize {
    let next = Cell::all(puzzle.size())
        .enumerate()
        .skip(from)
        .find(|(_, cell)| cells.get(*cell).is_none());
    let Some((index, cell)) = next else {
        return 1;
    };
    let mut found = 0;
    for hand in puzzle.rules().hands {
        if found == limit {
            break;
        }
        cells.set(cell, Some(hand));
        // A rule that is broken among the filled cells stays broken.
        if violations(puzzle, cells).is_empty() {
            found += fillings(puzzle, cells, index + 1, limit - found);
        }
    }
    cells.set(cell, None);
    found
}

/// The number of solutions of a board, counted to two by trying every hand
/// in every empty cell. The exact solver has to agree.
fn solutions(puzzle: &Puzzle) -> usize {
    let found = fillings(puzzle, &mut puzzle.givens().clone(), 0, 2);
    assert_eq!(found, ExactSolver::new().count(puzzle, 2), "{puzzle}");
    found
}

/// The cells and hands of some actions, as the command-line tool lists
/// them.
fn cells(actions: &[Action]) -> String {
    let cells = actions.iter().map(|action| {
        let (cell, hand) = (action.cell(), action.hand());
        let relation = match action {
            Action::Place { .. } => "=",
            Action::Eliminate { .. } => "!=",
        };
        let (row, col) = (cell.row + 1, cell.col + 1);
        format!("r{row}c{col}{relation}{}", hand.letter())
    });
    cells.collect::<Vec<String>>().join(" ")
}

/// A step as `docs/techniques.md` writes it below a board.
fn step_line(step: &Step) -> String {
    let mut line = format!("{}: {}", step.technique, cells(&step.actions));
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        line += &format!(" (chain of {})", chain_length(chain, contradiction));
    }
    line
}

/// The technique of a deduction of a chain, which has only its reason.
fn technique_of(reason: &Reason) -> Technique {
    let reach = |excluded: &[Excluded]| excluded.iter().map(|one| one.why.reach()).max();
    match reason {
        Reason::LastHand { excluded, .. } if reach(excluded) > Some(0) => Technique::LinkedLastHand,
        Reason::LastPlace { blocked, .. } if reach(blocked) > Some(0) => Technique::LinkedLastPlace,
        // The name of any other reason is that of its technique.
        _ => {
            let kind = format!("{reason:?}");
            let named = |technique: &Technique| kind.starts_with(&format!("{technique:?} "));
            let technique = Technique::ALL.into_iter().find(named);
            technique.expect("a chain is made of techniques that need no other chain")
        }
    }
}

/// The chain of a what-if as `docs/techniques.md` writes it, or nothing for
/// another step.
fn chain_lines(step: &Step) -> Vec<String> {
    let Reason::WhatIf {
        cell,
        assumed,
        chain,
        contradiction,
    } = &step.reason
    else {
        return Vec::new();
    };
    let place = |cell, hand| cells(&[Action::Place { cell, hand }]);
    let mut lines = vec![format!("suppose {}", place(*cell, *assumed))];
    for deduction in deductions(chain) {
        let actions: Vec<Action> = deduction.iter().map(|link| link.action).collect();
        lines.push(format!(
            "round {}, {}: {}",
            deduction[0].round,
            technique_of(&deduction[0].reason),
            cells(&actions)
        ));
    }
    lines.push(match contradiction {
        Contradiction::Conflict { cell } => {
            let [rock, paper] = [Hand::Rock, Hand::Paper].map(|hand| place(*cell, hand));
            format!("contradiction: {rock} and {paper} at once")
        }
        Contradiction::Rule { violation } => format!("contradiction: {violation}"),
        Contradiction::NoHand { cell, .. } => {
            let (row, col) = (cell.row + 1, cell.col + 1);
            format!("contradiction: r{row}c{col} has no hand left")
        }
        Contradiction::NoPlace { .. } => panic!("no example of the page ends like this"),
    });
    lines
}

/// The sections of a page whose headings of the second level start with
/// `start`, each as the rest of its heading and the text below it.
fn sections<'a>(page: &'a str, start: &str) -> Vec<(&'a str, &'a str)> {
    let sections = page.split("\n## ").skip(1);
    sections
        .filter_map(|section| section.strip_prefix(start))
        .map(|section| section.split_once('\n').expect("a heading ends"))
        .collect()
}

/// Checks that a step follows from its board: a hand that it places is the
/// only one that a solution of the board has there, and one that it rules
/// out is in none.
fn check_soundness(puzzle: &Puzzle, step: &Step) {
    let exact = ExactSolver::new();
    for action in &step.actions {
        for hand in puzzle.rules().hands {
            let is_out = match action {
                Action::Place { .. } => hand != action.hand(),
                Action::Eliminate { .. } => hand == action.hand(),
            };
            if is_out {
                let tried = with(puzzle, action.cell(), hand);
                assert_eq!(exact.count(&tried, 1), 0, "{action:?}: {puzzle}");
            }
        }
    }
}

/// The hands of neighbouring cells that a step goes through one by one, as
/// the page writes them: the ways to complete a line, also the line of a
/// side of a rectangle, and those to fill a group of three cells or more.
fn ways(step: &Step) -> Vec<String> {
    let lists: Vec<&Vec<Hand>> = match &step.reason {
        Reason::LineEnumeration { completions, .. } | Reason::LineFit { completions, .. } => {
            completions.iter().collect()
        }
        Reason::Rectangle {
            sides, completions, ..
        } => {
            let of_a_side = sides.iter().flat_map(|side| match &side.why {
                Link::List { completions, .. } => completions.as_slice(),
                _ => &[],
            });
            completions.iter().chain(of_a_side).collect()
        }
        Reason::LineCount { units, .. } | Reason::HandFit { units, .. } => units
            .iter()
            .filter(|unit| unit.cells.len() > 2)
            .flat_map(|unit| unit.states.iter().map(|state| &state.hands))
            .collect(),
        _ => Vec::new(),
    };
    let written = |hands: &Vec<Hand>| {
        let letters: Vec<String> = hands.iter().map(|hand| hand.letter().to_string()).collect();
        format!("`{}`", letters.join(" "))
    };
    lists.into_iter().map(written).collect()
}

/// The first steps that the solver takes on a puzzle, `count` of them or
/// fewer where it stops before.
fn first_steps(puzzle: &Puzzle, count: usize) -> Vec<Step> {
    let solver = LogicSolver::default();
    let mut placed = puzzle.givens().clone();
    let mut marks = Marks::new(puzzle.size());
    let mut steps = Vec::new();
    while steps.len() < count {
        let next = solver.next_step_with_marks(puzzle, &placed, &marks);
        let Some(step) = next.expect("the solver knows the game") else {
            break;
        };
        marks.record(&step);
        for action in &step.actions {
            if let Action::Place { cell, hand } = *action {
                placed.set(cell, Some(hand));
            }
        }
        steps.push(step);
    }
    steps
}

/// The puzzles that a puzzle becomes when it loses one of its clues.
fn with_a_clue_less(puzzle: &Puzzle) -> Vec<Puzzle> {
    let mut puzzles = Vec::new();
    for cell in Cell::all(puzzle.size()) {
        let mut fewer = puzzle.clone();
        if fewer.remove_given(cell).is_some() {
            puzzles.push(fewer);
        }
    }
    for edge in Edge::all(puzzle.size()) {
        let mut fewer = puzzle.clone();
        if fewer.remove_sign(edge).is_some() {
            puzzles.push(fewer);
        }
    }
    puzzles
}

/// Holds a block to the solver that shows a board with one or more steps
/// below it: they are the first ones that the solver takes there. Returns
/// the steps.
fn check_example(heading: &str, block: &[&str]) -> Vec<Step> {
    let solver = LogicSolver::default();
    let (puzzle, below) = board_and_lines(block);
    assert!(!below.is_empty(), "{heading}: a board has no step");
    let steps = first_steps(&puzzle, below.len());
    let told: Vec<String> = steps.iter().map(step_line).collect();
    assert_eq!(below, told, "{heading}");
    for step in &steps {
        check_soundness(&puzzle, step);
    }

    // The board is one that can come up in a game: it can be completed.
    // Those of the techniques that look at more than one line at a time, and
    // no others, have a single solution, which a hint asks for, and the
    // technique is the hardest one that they need.
    let first = &steps[0];
    let is_puzzle = matches!(
        first.reason,
        Reason::Rectangle { .. } | Reason::WhatIf { .. }
    );
    let solutions = solutions(&puzzle);
    assert!(solutions > 0, "{heading}");
    assert_eq!(solutions == 1, is_puzzle, "{heading}");
    if is_puzzle {
        let solved = solver.solve_with_difficulty(&puzzle);
        let rating = solved.expect("the solver knows the game").difficulty;
        assert_eq!(rating, Some(first.technique.difficulty()), "{heading}");
    }

    // Every clue has a part in the example: without it the solver takes
    // other steps or has other reasons for them, or the board has several
    // solutions where it has to have one. Of the puzzles with two hands the
    // page says that the solution alone needs every clue. Only the row of
    // the `last-pair` has a hand more: a paper in a cell that would be paper
    // anyway if the pair were rock.
    for fewer in with_a_clue_less(&puzzle) {
        let is_needed = is_puzzle && ExactSolver::new().count(&fewer, 2) > 1;
        let is_spare = !is_needed && first_steps(&fewer, below.len()) == steps;
        assert!(
            !is_spare || first.technique == Technique::LastPair,
            "{heading}: the board can do with less:\n{fewer}"
        );
        if is_puzzle && puzzle.rules() == TWO {
            assert!(is_needed, "{heading}: one solution is left:\n{fewer}");
        }
    }
    steps
}

/// Holds the examples of one game in `docs/techniques.md` to the solver.
/// The headings of the second level that start with `game` name the tiers,
/// and those of the third level number and name the techniques, which have
/// to be those of the ladder. Returns every step that the page shows.
fn check_techniques(game: &str, ladder: &[Technique]) -> Vec<Step> {
    let document = document("techniques.md");
    let mut described = Vec::new();
    let mut steps = Vec::new();
    for (tier, parts) in sections(&document, game) {
        for part in parts.split("\n### ").skip(1) {
            let (heading, body) = part.split_once('\n').expect("a heading ends");
            let named: Vec<Technique> = heading
                .split("(`")
                .skip(1)
                .map(|name| {
                    let (name, _) = name.split_once("`)").expect("the name ends");
                    let technique = ladder.iter().find(|one| one.to_string() == name);
                    *technique.unwrap_or_else(|| panic!("{name} is no technique"))
                })
                .collect();
            for technique in &named {
                described.push(*technique);
                let number = described.len();
                assert!(heading.contains(&format!("{number}. ")), "{heading}");
                let name = technique.difficulty().to_string();
                assert!(tier.contains(&name), "{heading}: {tier}");
            }

            // Every block is a board with its steps or the chain of the
            // step above it.
            let mut shown = Vec::new();
            let mut chain: Vec<String> = Vec::new();
            for block in blocks(body) {
                if block[0].starts_with("suppose ") {
                    assert_eq!(block, chain, "{heading}");
                    chain.clear();
                    continue;
                }
                assert!(chain.is_empty(), "{heading}: a chain is not told");
                let taken = check_example(heading, &block);
                chain = chain_lines(taken.last().expect("a board has a step"));
                for way in taken.iter().flat_map(ways) {
                    assert!(body.contains(&way), "{heading}: {way} is not told");
                }
                shown.extend(taken.iter().map(|step| step.technique));
                steps.extend(taken);
            }
            assert!(chain.is_empty(), "{heading}: a chain is not told");
            shown.dedup();
            assert_eq!(shown, named, "{heading}");
        }
    }
    assert_eq!(described, ladder);
    steps
}

#[test]
fn every_example_of_the_techniques_is_the_step_of_the_solver() {
    let page = document("techniques.md");
    let [two, three] = ["Two hands", "Three hands"].map(|game| {
        let heading = format!("\n## {game}: how to read this part\n");
        between(&page, &heading, "\n## ")
    });
    check_told(
        two,
        "When a clue on one of them plays no part in the step, the puzzle would have more than \
         one solution without it.",
    );
    check_told(
        three,
        "When a clue on one of them plays no part in the step, the puzzle needs it all the same. \
         Without it, there would be more than one solution, or the solver would take another \
         step first.",
    );

    let steps = check_techniques("Two hands: ", &Technique::LADDER);
    // The rectangles have a side of every kind that the page tells about, and
    // one of them leaves more than one way.
    let rectangles = steps.iter().filter_map(|step| match &step.reason {
        Reason::Rectangle { sides, total, .. } => Some((sides, *total)),
        _ => None,
    });
    let (sides, totals): (Vec<_>, Vec<u16>) = rectangles.unzip();
    let of_a_kind = |is_kind: fn(&Link) -> bool| {
        let mut links = sides.iter().flat_map(|sides| sides.iter());
        links.any(|side| is_kind(&side.why))
    };
    assert!(of_a_kind(|link| matches!(link, Link::Sign { .. })));
    assert!(of_a_kind(|link| matches!(link, Link::EqualPair { .. })));
    assert!(of_a_kind(
        |link| matches!(link, Link::Count { pairs, .. } if !pairs.is_empty())
    ));
    assert!(of_a_kind(|link| matches!(link, Link::List { .. })));
    assert!(totals.iter().any(|total| *total > 1), "{totals:?}");

    let steps = check_techniques("Three hands: ", &Technique::THREE_HAND_LADDER);
    // One of them needs what an earlier step has ruled out.
    let noted = |step: &Step| format!("{:?}", step.reason).contains("Noted");
    assert!(steps.iter().any(noted));
}

/// Three techniques count the hands that a row holds already. The example of
/// each is still a step when a hand more stands in any other row.
#[test]
fn a_count_takes_the_hands_of_its_row_alone() {
    let page = document("techniques.md");
    let solver = LogicSolver::default();
    for (heading, sentence) in [
        (
            "\n### 7. Counting x pairs (`cross-pair-count`)\n",
            "When the rocks that the row holds already and the pairs together are all the rocks \
             that it may hold,",
        ),
        (
            "\n### 10. Counting groups (`group-count`)\n",
            "When the papers that the row holds already and the groups together make as many \
             papers as it may hold,",
        ),
        (
            "\n### 11. Balanced block (`balanced-block`)\n",
            "When the rocks that the row holds already, two for every block and one for every `x` \
             pair beside it are all that it may hold,",
        ),
    ] {
        let section = between(&page, heading, "\n##");
        check_told(section, sentence);
        for block in blocks(section) {
            let (puzzle, _) = board_and_lines(&block);
            let step = first_steps(&puzzle, 1).remove(0);
            // The step is about the first row.
            for cell in Cell::all(puzzle.size()).filter(|cell| cell.row > 0) {
                for hand in TWO.hands {
                    let more = with(&puzzle, cell, hand);
                    let steps = solver.instances(&more, more.givens());
                    let steps = steps.expect("the solver knows the game");
                    assert!(steps.contains(&step), "{heading}:\n{more}");
                }
            }
        }
    }
}

/// The number of ways to fill the empty cells of a line without breaking a
/// rule, found by trying every hand. No other line counts.
fn ways_of_line(puzzle: &Puzzle, placed: &Grid, line: Line) -> usize {
    fn count(puzzle: &Puzzle, cells: &mut Grid, line: Line) -> usize {
        if !violations(puzzle, cells).is_empty() {
            return 0;
        }
        let mut of_the_line = line.cells(puzzle.size());
        let Some(empty) = of_the_line.find(|cell| cells.get(*cell).is_none()) else {
            return 1;
        };
        let mut found = 0;
        for hand in puzzle.rules().hands {
            cells.set(empty, Some(hand));
            found += count(puzzle, cells, line);
        }
        cells.set(empty, None);
        found
    }
    let mut cells = Grid::new(puzzle.size());
    for cell in line.cells(puzzle.size()) {
        cells.set(cell, placed.get(cell));
    }
    count(puzzle, &mut cells, line)
}

/// For every rectangle among the steps of an expert puzzle, the number of
/// ways that its row has without it.
fn ways_without_the_rectangles(size: u8, style: Style, seed: u64) -> Vec<usize> {
    let params = GeneratorParams {
        style,
        difficulty: Some(Difficulty::Expert),
        ..GeneratorParams::new(TWO, size)
    };
    let made = generate_seeded(seed, &params).expect("the request is offered");
    let solved = LogicSolver::default().solve_with_difficulty(&made.puzzle);
    let mut placed = made.puzzle.givens().clone();
    let mut ways = Vec::new();
    for step in solved.expect("the solver knows the game").steps {
        if let Reason::Rectangle { line, total, .. } = step.reason {
            assert!(total <= LogicConfig::default().max_completions.into());
            ways.push(ways_of_line(&made.puzzle, &placed, line));
        }
        for action in step.actions {
            placed.set(action.cell(), Some(action.hand()));
        }
    }
    ways
}

/// The list of ways that ends a rectangle is short, but the row can have many
/// more ways without it. The page says how many they are on each of its
/// boards, and that a long list is the usual case from 6x6 on.
#[test]
fn a_rectangle_makes_the_list_of_its_row_short() {
    let page = document("techniques.md");
    let section = between(&page, "\n### 13. Rectangle (`rectangle`)\n", "\n## ");
    let mut before = Vec::new();
    for part in section.split("\n```text\n").skip(1) {
        let (block, below) = part.split_once("\n```\n").expect("a fence ends the block");
        let (puzzle, _) = board_and_lines(&block.lines().collect::<Vec<&str>>());
        let [step] = &first_steps(&puzzle, 1)[..] else {
            panic!("the board has a step");
        };
        let Reason::Rectangle { line, total, .. } = step.reason else {
            panic!("the step is a rectangle");
        };
        let ways = ways_of_line(&puzzle, puzzle.givens(), line);
        assert!(ways > total.into(), "{puzzle}");
        let named = ["no", "one", "two", "three", "four", "five", "six", "seven"][ways];
        check_told(below, &format!("can be completed in {named} ways"));
        before.push(ways);
    }
    assert!(before.iter().any(|ways| *ways > 3), "{before:?}");

    // When a rectangle is needed, and what the limit of three is a limit of:
    // all the ways of the row of a side, but only the ways that fit the
    // rectangle for the row that is filled.
    for sentence in [
        "Go through the ways that respect it, as in [all \
         completions](#12-all-completions-line-enumeration). A cell that is the same in all of \
         them is certain. The solver does this only when there are at most three of them.",
        "You need it when the row has too many ways to list without the sign, or when it has few \
         and they agree on no empty cell.",
        "It never goes around more than four cells, and it never uses a list of more than three \
         ways. For a side that it knows from all completions, the list has all the ways of the row \
         of this side. For the row that it fills, the list has only the ways that fit the \
         rectangle. How many ways this row has without the rectangle makes no difference.",
    ] {
        check_told(section, sentence);
    }
    check_told(
        section,
        "This row had three ways from the start: a row of four that holds a hand never has more. \
         On a board of 6x6 or larger, the row usually has more than three,",
    );
    // The seeds are few, and at 8x8 not the first ones, for the sake of time.
    for (size, seeds) in [(4, 0..20), (6, 0..20), (8, 3..9), (10, 0..3)] {
        let mut ways = Vec::new();
        for style in [Style::Mixed, Style::SignHeavy] {
            let of_a_puzzle = |seed| ways_without_the_rectangles(size, style, seed);
            ways.extend(seeds.clone().flat_map(of_a_puzzle));
        }
        let long = ways.iter().filter(|ways| **ways > 3).count();
        if size == 4 {
            assert_eq!(long, 0, "{ways:?}");
        } else {
            assert!(2 * long > ways.len(), "{size}: {ways:?}");
        }
    }
}

/// What `docs/techniques.md` calls a reason why a cell cannot hold a hand.
fn reason_name(why: &Exclusion) -> &'static str {
    match why {
        Exclusion::Noted => "note",
        Exclusion::Quota { .. } => "full count",
        Exclusion::Triple { .. } => "three in a row",
        Exclusion::Differ { .. } => panic!("no puzzle that is made has an x"),
        Exclusion::PairQuota { .. } => "pair without room",
        Exclusion::PairCapped { .. } => "capped pair",
        Exclusion::Linked { .. } => match why.reach() {
            1 => "look through one sign",
            2 => "look along two signs",
            _ => panic!("the page shows no longer look"),
        },
    }
}

#[test]
fn the_reasons_why_a_cell_cannot_hold_a_hand_are_those_of_the_solver() {
    let document = document("techniques.md");
    let found = sections(&document, "Three hands: why a cell cannot hold a hand");
    let [(_, text)] = found[..] else {
        panic!("{} sections", found.len());
    };
    let shown = blocks(text);
    let [block] = &shown[..] else {
        panic!("{} boards", shown.len());
    };
    let (puzzle, below) = board_and_lines(block);
    assert!(solutions(&puzzle) > 0);
    let solver = LogicSolver::default();
    let mut names = Vec::new();
    for line in below {
        let (claim, name) = line.split_once(": ").expect("a claim has a reason");
        let eliminate = Cell::all(puzzle.size())
            .flat_map(|cell| {
                puzzle
                    .rules()
                    .hands
                    .into_iter()
                    .map(move |hand| (cell, hand))
            })
            .map(|(cell, hand)| Action::Eliminate { cell, hand })
            .find(|action| cells(&[*action]) == claim);
        let action = eliminate.unwrap_or_else(|| panic!("{claim} is about no cell"));
        let (cell, hand) = (action.cell(), action.hand());
        assert_eq!(ExactSolver::new().count(&with(&puzzle, cell, hand), 1), 0);

        // With another hand ruled out as well, the cell takes the third one,
        // and the solver has to say what rules out the first.
        let mut marks = Marks::new(puzzle.size());
        let mut others = puzzle
            .rules()
            .hands
            .into_iter()
            .filter(|other| *other != hand);
        marks.insert(cell, others.next().expect("there are three hands"));
        let instances = solver.instances_with_marks(&puzzle, puzzle.givens(), &marks);
        let instances = instances.expect("the solver knows the game");
        let why = instances.iter().find_map(|step| match &step.reason {
            Reason::LastHand { excluded, .. } if step.actions[0].cell() == cell => {
                excluded.iter().find(|one| one.hand == hand)
            }
            _ => None,
        });
        let why = &why.unwrap_or_else(|| panic!("{claim} does not hold")).why;
        assert_eq!(name, reason_name(why), "{claim}");
        names.push(name);
    }
    // The board has every reason but a note, which stands on no board, and
    // the list below it explains them all.
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 6, "{names:?}");
    assert_eq!(text.matches("\n- **").count(), 7);
}

#[test]
fn the_easy_techniques_use_notes_in_a_harder_puzzle_only() {
    let document = document("techniques.md");
    let words = document.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(
        "In an easy puzzle it needs only what stands on the board. In a hard, an expert or a \
         master one these techniques also use what you have written down."
    ));
    // The steps of the easy tier that rest on a note, in a few puzzles. Those
    // that are expert are made on the larger board only.
    let noted = |size, difficulty| {
        let params = GeneratorParams {
            difficulty: Some(difficulty),
            ..GeneratorParams::new(THREE, size)
        };
        let steps = (0..10).flat_map(|seed| {
            let made = generate_seeded(seed, &params).expect("the request is offered");
            let solved = LogicSolver::default().solve_with_difficulty(&made.puzzle);
            solved.expect("the solver knows the game").steps
        });
        steps
            .filter(|step| step.technique.difficulty() == Difficulty::Easy)
            .filter(|step| format!("{:?}", step.reason).contains("Noted"))
            .count()
    };
    assert_eq!(noted(6, Difficulty::Easy), 0);
    assert_eq!(noted(9, Difficulty::Easy), 0);
    assert!(noted(6, Difficulty::Hard) > 0);
    assert!(noted(9, Difficulty::Expert) > 0);
    assert!(noted(6, Difficulty::Master) > 0);
}

/// Plays a puzzle with nothing but hints, after one right entry if there is
/// one, and returns the steps of the hints. What a hint rules out goes into
/// the notes.
fn hints_after(puzzle: &Puzzle, entry: Option<(Cell, Hand)>) -> Vec<Step> {
    let solver = LogicSolver::default();
    let mut board = Board::new(puzzle.givens().clone());
    if let Some((cell, hand)) = entry {
        assert_eq!(puzzle.givens().get(cell), None);
        board.set(cell, Some(hand));
    }
    let mut hints = Vec::new();
    while let Ok(Hint::Step(step)) = solver.hint(puzzle, &board) {
        for action in &step.actions {
            match *action {
                Action::Place { cell, hand } => board.set(cell, Some(hand)),
                Action::Eliminate { cell, hand } => {
                    let note = board.note(cell);
                    let all = HandSet::from_iter(puzzle.rules().hands);
                    let mut note = if note.is_empty() { all } else { note };
                    note.remove(hand);
                    board.set_note(cell, note);
                }
            }
        }
        hints.push(step);
    }
    assert!(board.cells().is_full());
    hints
}

/// Checks that `docs/techniques.md` has a sentence in the section on the tier
/// master of either game.
fn check_told_of_both_games(sentence: &str) {
    let document = document("techniques.md");
    for section in ["Two hands: master", "Three hands: master"] {
        let found = sections(&document, section);
        assert_eq!(found.len(), 1, "{section}");
        check_told(found[0].1, sentence);
    }
}

/// The lengths of the what-ifs among some steps, as the page counts them.
fn lengths_of(steps: &[Step]) -> Vec<usize> {
    let lengths = steps.iter().filter_map(|step| match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => Some(chain_length(chain, contradiction)),
        _ => None,
    });
    lengths.collect()
}

/// Both pages say that a master puzzle has no upper limit, and what the two
/// names of a what-if mean.
#[test]
fn a_master_puzzle_has_no_upper_limit() {
    let page = document("rules.md");
    check_told(&page, "Master has no upper limit.");
    for part in [
        "The difficulties with two hands",
        "The difficulties with three hands",
    ] {
        let mut parts = page.split("\n### ").skip(1);
        let text = parts.find_map(|text| text.strip_prefix(part));
        check_told(
            text.expect("the heading is there"),
            "A master puzzle sets no limit to this. It can ask \"what if?\" many times, and the \
             reasoning behind one question can be long. Every puzzle that needs a \"what if?\" at \
             all is a master puzzle.",
        );
    }
    check_told_of_both_games("A long chain has no upper end:");
    check_told(
        &document("techniques.md"),
        "- Up to **four** deductions make a *what if?*. - **Five or more** make a *what if? with \
         a long chain*.",
    );
    check_told(
        &document("techniques.md"),
        "- A length of up to **four** makes a *what if?*. - A length of **five or more** makes a \
         *what if? with a long chain*.",
    );
    let config = LogicConfig::default();
    assert_eq!((config.short_chain, config.long_chain), (4, None));

    // The two what-ifs are the only techniques of the tier, and the tier is
    // the last one.
    assert_eq!(Difficulty::ALL.last(), Some(&Difficulty::Master));
    let what_ifs = [Technique::WhatIfShort, Technique::WhatIfLong];
    for ladder in [&Technique::LADDER[..], &Technique::THREE_HAND_LADDER] {
        let of_the_tier = ladder
            .iter()
            .filter(|technique| technique.difficulty() == Difficulty::Master);
        assert!(of_the_tier.eq(&what_ifs), "{ladder:?}");
    }
}

#[test]
fn a_hint_can_show_a_longer_chain_than_the_way_of_the_solver() {
    check_told_of_both_games(
        "After cells of your own, the chain of a hint can be longer than any on the way of the \
         solver.",
    );
    // One right entry that the solver would not have made yet.
    for (rules, seed, cell) in [
        (TWO, 132, Cell { row: 2, col: 1 }),
        (THREE, 7, Cell { row: 2, col: 3 }),
    ] {
        let params = GeneratorParams {
            difficulty: Some(Difficulty::Master),
            ..GeneratorParams::new(rules, 6)
        };
        let made = generate_seeded(seed, &params).expect("the request is offered");
        assert_eq!(made.difficulty, Difficulty::Master);
        // Without the entry the hints are the way of the solver, on which
        // every chain is a short one.
        let hints = hints_after(&made.puzzle, None);
        let solved = LogicSolver::default().solve_with_difficulty(&made.puzzle);
        assert_eq!(hints, solved.expect("the solver knows the game").steps);
        let own = lengths_of(&hints).into_iter().max();
        assert!(own.is_some_and(|longest| longest <= 4), "{own:?}");

        let entry = (cell, made.solution.get(cell));
        let hints = hints_after(&made.puzzle, Some(entry));
        let longest = lengths_of(&hints).into_iter().max();
        assert!(longest > own, "{longest:?}");
        let mut techniques = hints.iter().map(|step| step.technique);
        assert!(techniques.any(|technique| technique == Technique::WhatIfLong));
    }
}

#[test]
fn no_hint_is_harder_than_the_difficulty_as_far_as_is_known() {
    check_told_of_both_games(
        "In a puzzle from easy to expert, no hint that is harder than the difficulty is known \
         there either.",
    );
    check_told(
        &document("rules.md"),
        "If you follow the hints of the app from the start, none of them is harder than the \
         difficulty says. When you fill in cells of your own as well, no harder hint is known in an \
         easy, a medium, a hard or an expert puzzle. In a master puzzle no hint can be harder, \
         because master is the highest of the five.",
    );
    check_told_of_both_games(
        "In a master puzzle no hint can be harder: a \"what if?\" is the hardest step there is, \
         however long its chain is.",
    );
    // A small sample of what the sentences are about: puzzles of every such
    // difficulty that is offered at a size, each played with hints alone and
    // after each of a few right entries. The tests of the solver look at
    // many more.
    for (rules, size) in [(TWO, 6), (THREE, 6), (THREE, 9)] {
        for difficulty in Difficulty::ALL {
            let params = GeneratorParams {
                difficulty: Some(difficulty),
                ..GeneratorParams::new(rules, size)
            };
            if difficulty == Difficulty::Master || !params.is_offered() {
                continue;
            }
            for seed in 0..4 {
                let made = generate_seeded(seed, &params).expect("the request is offered");
                let empty =
                    Cell::all(size).filter(|cell| made.puzzle.givens().get(*cell).is_none());
                let entries = empty.step_by(5).map(|cell| (cell, made.solution.get(cell)));
                for entry in std::iter::once(None).chain(entries.map(Some)) {
                    let hints = hints_after(&made.puzzle, entry);
                    let hardest = hints.iter().map(|step| step.technique.difficulty()).max();
                    assert!(hardest <= Some(difficulty), "{entry:?}: {}", made.puzzle);
                }
            }
        }
    }
}

/// The puzzle of `WITHOUT_A_HINT` in the tests of the solver, which are in
/// `logic/three/hint/tests.rs`.
const WITHOUT_A_HINT: &str = "hands=3
    +-------------------+
    | .=. . . . . . . . |
    |       ^     ^     |
    | . . . . . .>. . . |
    |       ^ v         |
    | . .>. . . . .>. . |
    | v                 |
    | . . .<. . .>. . . |
    |   ^   ^       = = |
    | .<. . .<.>. . . . |
    |                   |
    | . . . . . . . . . |
    |   ^     ^   v     |
    | . .>. .<. . .>.<. |
    | =           ^   v |
    | . . P . . .>.<. . |
    |   ^       =       |
    | .<.>.>. .>.=. .<. |
    +-------------------+";

#[test]
fn a_board_that_lacks_notes_can_be_without_any_hint() {
    check_told(
        &document("techniques.md"),
        "Keep the notes that the hints ask for. As long as you do, no board without a hint is known \
         in a puzzle that the game makes. Where some of them are missing, a board of a master \
         puzzle can be without any hint.",
    );
    let puzzle: Puzzle = WITHOUT_A_HINT.parse().expect("the text draws a puzzle");
    let solver = LogicSolver::default();
    let solved = solver.solve_with_difficulty(&puzzle);
    let solved = solved.expect("the solver knows the game");
    assert_eq!(solved.difficulty, Some(Difficulty::Master));

    // The board of that test, with its three entries and its notes.
    let [rock, paper, scissors] = Hand::ALL;
    let mut board = Board::new(puzzle.givens().clone());
    for (row, col, hand) in [(0, 6, rock), (1, 5, scissors), (1, 6, paper)] {
        board.set(Cell { row, col }, Some(hand));
    }
    for (row, col, hands) in [
        (6, 6, [rock, paper]),
        (8, 3, [rock, paper]),
        (8, 8, [paper, scissors]),
    ] {
        board.set_note(Cell { row, col }, HandSet::from_iter(hands));
    }
    assert_eq!(solver.hint(&puzzle, &board), Ok(Hint::Stuck));

    // With this note, which is missing on that board, there is a hint. It is a
    // note that a hint asks for: the solver rules the rock out there on its way
    // from the givens.
    let cell = Cell { row: 8, col: 0 };
    let asked = Action::Eliminate { cell, hand: rock };
    let mut way = solved.steps.iter();
    assert!(way.any(|step| step.actions.contains(&asked)));
    board.set_note(cell, HandSet::from_iter([paper, scissors]));
    let hint = solver.hint(&puzzle, &board);
    assert!(matches!(hint, Ok(Hint::Step(_))), "{hint:?}");
}

/// Checks the boards on which `docs/rules.md` solves a puzzle from start to
/// end: the first one is the easy puzzle of a seed with mixed clues, every
/// other one has the same signs and more cells of the only solution, and the
/// last one has them all.
fn check_solved_puzzle(boards: &[Puzzle], rules: Rules, size: u8, seed: u64) {
    assert!(boards.len() > 2);
    let params = GeneratorParams {
        difficulty: Some(Difficulty::Easy),
        ..GeneratorParams::new(rules, size)
    };
    assert_eq!(params.style, Style::Mixed);
    let generated = generate_seeded(seed, &params).expect("the request is offered");
    assert_eq!(boards[0], generated.puzzle);
    assert_eq!(generated.difficulty, Difficulty::Easy);

    assert!(boards.iter().all(|board| solutions(board) == 1));
    let solution = match ExactSolver::new().uniqueness(&boards[0]) {
        Uniqueness::Unique(solution) => solution,
        other => panic!("{other:?}"),
    };
    for pair in boards.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        assert_eq!(before.signs(), after.signs());
        assert!(before.givens().count() < after.givens().count());
        for (cell, hand) in before.givens().filled() {
            assert_eq!(after.givens().get(cell), Some(hand), "{after}");
        }
        assert!(solution.satisfies(after), "{after}");
    }
    assert!(boards.last().expect("there are boards").givens().is_full());
}

/// The heading in `docs/rules.md` above the board with the notes.
const NOTES: &str = "\n### When a step fills no cell\n";

#[test]
fn the_puzzles_of_the_rules_are_solved_as_the_page_tells() {
    let document = document("rules.md");
    let words = document.split_whitespace().collect::<Vec<&str>>().join(" ");
    let boards = |text: &str| -> Vec<Puzzle> {
        let blocks = blocks(text);
        blocks.iter().map(|block| board(block)).collect()
    };
    let game = |name: &str| {
        let found = sections(&document, name);
        assert_eq!(found.len(), 1, "{name}");
        found[0].1
    };

    let two = boards(game("The game with two hands"));
    check_solved_puzzle(&two, TWO, 4, 13);
    assert!(words.contains("the easy 4x4 puzzle with two hands, mixed clues and the seed 13."));

    let (solved, noted) = game("The game with three hands")
        .split_once(NOTES)
        .expect("the section is there");
    let three = boards(solved);
    check_solved_puzzle(&three, THREE, 6, 28);
    assert!(words.contains("is the easy 6x6 puzzle with mixed clues and the seed 28."));

    // Every board of the page belongs to one of the two puzzles, but for
    // the one that shows what a note is for.
    let [board] = &boards(noted)[..] else {
        panic!("one board shows the notes");
    };
    assert_eq!(two.len() + three.len() + 1, blocks(&document).len());
    assert!(solutions(board) > 0);
    let solver = LogicSolver::default();
    let mut marks = Marks::new(board.size());
    for told in ["line-count: r1c2!=R", "line-count: r1c2=P"] {
        let step = solver.next_step_with_marks(board, board.givens(), &marks);
        let step = step.expect("the solver knows the game");
        let step = step.expect("the solver has a step");
        assert_eq!(step_line(&step), told);
        check_soundness(board, &step);
        marks.record(&step);
    }
}

#[test]
fn an_easy_puzzle_of_any_difficulty_is_not_the_easy_puzzle_of_its_seed() {
    let document = document("rules.md");
    assert!(document.contains("*Any* is a choice of its own."));
    let any = GeneratorParams::new(TWO, 6);
    let easy = GeneratorParams {
        difficulty: Some(Difficulty::Easy),
        ..any
    };
    let [any, easy] = [any, easy].map(|params| {
        let made = generate_seeded(2, &params);
        made.expect("the request is offered")
    });
    assert_eq!(any.difficulty, Difficulty::Easy);
    assert_eq!(easy.difficulty, Difficulty::Easy);
    assert_ne!(any.puzzle, easy.puzzle);
}

#[test]
fn the_rules_list_what_the_generator_offers() {
    let document = document("rules.md");
    let mut listed = Vec::new();
    for (rules, game) in [(TWO, "Two hands"), (THREE, "Three hands")] {
        for size in supported_sizes(rules) {
            let start = format!("| {game} | {size}x{size} | ");
            let row = document.lines().find_map(|line| line.strip_prefix(&start));
            let row = row.unwrap_or_else(|| panic!("no line for the size {size}"));
            let row = row.strip_suffix(" |").expect("the row ends");
            for (style, difficulties) in Style::ALL.into_iter().zip(row.split(" | ")) {
                listed.push((rules, *size, style, String::from(difficulties)));
            }
        }
    }
    let offered: Vec<_> = capabilities()
        .iter()
        .map(|entry| {
            let names = entry.difficulties.iter().map(Difficulty::to_string);
            let names: Vec<String> = names.collect();
            (entry.rules, entry.size, entry.style, names.join(", "))
        })
        .collect();
    assert_eq!(listed, offered);
    let rows = document.lines().filter(|line| line.contains(" hands | "));
    assert_eq!(rows.count() * Style::ALL.len(), offered.len());

    // The names of the styles that the command-line tool takes.
    for style in Style::ALL {
        assert!(document.contains(&format!("(`{style}`)")), "{style}");
    }
    let version = format!("This page was written for version {GENERATOR_VERSION}.");
    assert!(document.contains(&version), "{version}");
}

#[test]
fn a_puzzle_of_any_difficulty_can_be_one_that_the_rules_do_not_list() {
    check_told(
        &document("rules.md"),
        "Now and then it is one that the table does not have for its board and its clues.",
    );
    for (rules, size, style, seed, difficulty) in [
        (TWO, 4, Style::Mixed, 44, Difficulty::Master),
        (THREE, 9, Style::Classic, 8, Difficulty::Expert),
    ] {
        let any = GeneratorParams {
            style,
            ..GeneratorParams::new(rules, size)
        };
        let made = generate_seeded(seed, &any).expect("the request is offered");
        assert_eq!(made.difficulty, difficulty);
        let asked = GeneratorParams {
            difficulty: Some(difficulty),
            ..any
        };
        assert!(!asked.is_offered(), "{asked:?}");
    }
}

/// The puzzles of the first seeds of 6x6 with mixed clues, asked for with
/// `difficulty`, that are rated easy or medium, each with its rating.
fn easy_and_medium(rules: Rules, difficulty: Option<Difficulty>) -> Vec<(Puzzle, Difficulty)> {
    let params = GeneratorParams {
        difficulty,
        ..GeneratorParams::new(rules, 6)
    };
    let made = (0..60).map(|seed| generate_seeded(seed, &params).expect("the request is offered"));
    made.map(|made| (made.puzzle, made.difficulty))
        .filter(|(_, rating)| *rating <= Difficulty::Medium)
        .collect()
}

#[test]
fn the_comfort_that_the_rules_promise_needs_a_request_for_it() {
    let comfortable = |(puzzle, rating): &(Puzzle, Difficulty)| {
        let solver = LogicSolver::new(LogicConfig {
            max_tier: *rating,
            ..LogicConfig::default()
        });
        solver.comfortable(puzzle) == Ok(true)
    };
    let words = document("rules.md");
    let words = words.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(
        "When you ask for an easy or a medium puzzle, you get a comfortable one.** This is so in \
         both games."
    ));
    assert!(words.contains(
        "On a board of 6x6 with mixed clues, most of the easy and medium puzzles that come up \
         this way are not comfortable, in either game."
    ));

    for rules in [TWO, THREE] {
        for asked in [Difficulty::Easy, Difficulty::Medium] {
            let puzzles = easy_and_medium(rules, Some(asked));
            assert_eq!(puzzles.len(), 60);
            assert!(puzzles.iter().all(comfortable), "{rules:?}: {asked}");
        }

        // The puzzles of the same ratings that nobody asked for by them.
        let puzzles = easy_and_medium(rules, None);
        let not = puzzles.iter().filter(|one| !comfortable(one)).count();
        assert!(2 * not > puzzles.len(), "{not} of {}", puzzles.len());
    }
}

/// Whether a puzzle is comfortable in the words of `docs/rules.md`, where
/// `places` counts the places to look that the steps on a board make.
fn is_comfortable(puzzle: &Puzzle, solver: &LogicSolver, places: fn(&[Step]) -> usize) -> bool {
    let steps_on = |placed: &Grid| {
        let steps = solver.instances(puzzle, placed);
        steps.expect("the solver knows the game")
    };
    let steps = steps_on(puzzle.givens());
    let is_open = |cell: &Cell| {
        let mut actions = steps.iter().flat_map(|step| &step.actions);
        actions.any(|action| action.cell() == *cell)
    };
    if Cell::all(puzzle.size()).filter(is_open).count() < 3 {
        return false;
    }
    // The one order takes the first step of every list, the other the last.
    [true, false].into_iter().all(|is_first| {
        let mut placed = puzzle.givens().clone();
        while !placed.is_full() {
            let steps = steps_on(&placed);
            let empty = Cell::count(puzzle.size()) - placed.count();
            let taken = if is_first {
                steps.first()
            } else {
                steps.last()
            };
            let Some(step) = taken else {
                return false;
            };
            if empty > 1 && places(&steps) == 1 {
                return false;
            }
            for action in &step.actions {
                placed.set(action.cell(), Some(action.hand()));
            }
        }
        true
    })
}

/// The page tells exactly what comfortable means, and the solver means the
/// same. Many of the puzzles here have lost a clue, so not all of them are
/// comfortable; some fail for the sole reason that steps which fill the same
/// cells are one place.
#[test]
fn comfortable_means_what_the_rules_say() {
    // The two points of the definition, which `is_comfortable` follows.
    let page = document("rules.md");
    check_told(
        &page,
        "At the start there are at least three cells that you can work out.",
    );
    check_told(
        &page,
        "There are two orders of play on which you never come to a board with only one place to \
         look, as long as two or more cells are empty. A place is the cell, or the cells, that one \
         step fills. Two steps that fill the same cells are one place, whatever their techniques \
         are. The program that checks the puzzles keeps a list of all the steps that a technique \
         of this difficulty, or an easier one, can take. One of the two orders always takes the \
         first step on that list, and the other one always takes the last.",
    );
    let of_equal_cells = |steps: &[Step]| {
        let mut places: Vec<String> = steps.iter().map(|step| cells(&step.actions)).collect();
        places.sort();
        places.dedup();
        places.len()
    };
    for rules in [TWO, THREE] {
        let (mut comfortable, mut others, mut by_equal_cells) = (0, 0, 0);
        for asked in [Difficulty::Easy, Difficulty::Medium] {
            let solver = LogicSolver::new(LogicConfig {
                max_tier: asked,
                ..LogicConfig::default()
            });
            let params = GeneratorParams {
                difficulty: Some(asked),
                ..GeneratorParams::new(rules, 6)
            };
            for seed in 0..16 {
                let made = generate_seeded(seed, &params).expect("the request is offered");
                let mut puzzles = with_a_clue_less(&made.puzzle);
                puzzles.push(made.puzzle);
                for puzzle in puzzles {
                    let found = solver.comfortable(&puzzle) == Ok(true);
                    assert_eq!(
                        is_comfortable(&puzzle, &solver, of_equal_cells),
                        found,
                        "{asked}:\n{puzzle}"
                    );
                    comfortable += usize::from(found);
                    others += usize::from(!found);
                    let is_so = is_comfortable(&puzzle, &solver, <[Step]>::len);
                    by_equal_cells += usize::from(is_so != found);
                }
            }
        }
        let counts = [comfortable, others, by_equal_cells];
        assert!(!counts.contains(&0), "{rules:?}: {counts:?}");
    }
}

#[test]
fn one_kind_of_puzzle_is_comfortable_whatever_was_asked_for() {
    let words = document("rules.md");
    let words = words.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(
        "With three hands, hands only and a board of 6x6, every puzzle is made as an easy one. So \
         it is comfortable even when you left the difficulty open."
    ));
    let any = GeneratorParams {
        style: Style::Classic,
        ..GeneratorParams::new(THREE, 6)
    };
    let easy = GeneratorParams {
        difficulty: Some(Difficulty::Easy),
        ..any
    };
    let [any, easy] = [any, easy]
        .map(|params| move |seed| generate_seeded(seed, &params).expect("the request is offered"));
    for seed in 0..30 {
        assert_eq!(any(seed).puzzle, easy(seed).puzzle, "{seed}");
    }

    // Now and then a hand is there for the comfort alone.
    let solver = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Easy,
        ..LogicConfig::default()
    });
    let mut puzzle = any(834).puzzle;
    assert_eq!(solver.comfortable(&puzzle), Ok(true));
    assert!(puzzle.remove_given(Cell { row: 1, col: 0 }).is_some());
    assert_eq!(solutions(&puzzle), 1);
    assert_eq!(solver.solvable(&puzzle), Ok(true));
    assert_eq!(solver.comfortable(&puzzle), Ok(false));
}

/// A percentage of a table.
fn percentage(cell: &str) -> f64 {
    let number = cell.strip_suffix(" %").expect("a share");
    number.parse().expect("a number")
}

/// The counts and shares that `docs/rules.md` tells in words, each looked up
/// in the very cells of the record that its sentence speaks of. They say how
/// often the attempts of the generator reach a difficulty.
#[test]
fn the_reasons_for_the_missing_puzzles_are_in_the_record() {
    let record = record();
    let page = document("rules.md");
    let [two, three] = record
        .generated
        .each_ref()
        .map(|tables| Table::find(tables, &["Reached", "5 % or more", "Listed"]));
    let share = |table: &Table, line: &[&str; 3]| percentage(table.cell("Reached", line));

    check_told(
        &page,
        "A difficulty is on this list when at least one try in twenty reaches it.",
    );
    for table in [&two, &three] {
        let reached = table.column("Reached", &[]).into_iter().map(percentage);
        let listed = table.column("Listed", &[]).into_iter();
        for (reached, listed) in reached.zip(listed) {
            assert_eq!(reached >= 5.0, listed == "yes", "{reached}");
        }
    }

    // About one try in so many, give or take a tenth.
    for (sentence, table, line, tries) in [
        (
            "They exist, but only about one try in thirty makes one.",
            &two,
            ["4x4", "mixed", "master"],
            30.0,
        ),
        (
            "At 8x8 about one try in forty makes a hard puzzle,",
            &two,
            ["8x8", "classic", "hard"],
            40.0,
        ),
        (
            "and one in fourteen makes a master puzzle.",
            &two,
            ["8x8", "classic", "master"],
            14.0,
        ),
        (
            "At 12x12 about one try in thirty makes such a puzzle,",
            &two,
            ["12x12", "classic", "expert"],
            30.0,
        ),
        (
            "With mostly signs about one try in twenty-four makes such a puzzle,",
            &three,
            ["6x6", "sign-heavy", "expert"],
            24.0,
        ),
        (
            "At 9x9 about one try in twenty-six makes one,",
            &three,
            ["9x9", "classic", "expert"],
            26.0,
        ),
    ] {
        check_told(&page, sentence);
        let found = 100.0 / share(table, &line);
        assert!((found / tries - 1.0).abs() < 0.1, "{sentence}: {found}");
    }

    let sum = |table: &Table, names: &[&str], line: &[&str]| -> u32 {
        let counts = names.iter().flat_map(|name| table.counts(name, line));
        counts.sum()
    };
    check_told(
        &page,
        "Where the easy and the medium ones stop, only a rectangle or a \"what if?\" is left.",
    );
    assert_eq!(sum(&two, &["hard"], &["4x4"]), 0);
    check_told(
        &page,
        "At 6x6 not even one try in fifty makes a puzzle that is harder than medium.",
    );
    for cap in ["hard", "expert", "master"] {
        let line = ["6x6", "classic", cap];
        let harder = sum(&two, &["hard", "expert", "master"], &line);
        let all = harder + sum(&two, &["easy", "medium"], &line);
        assert!(50 * harder < all, "{cap}: {harder} of {all}");
    }
    check_told(&page, "and hard puzzles come up often.");
    for size in ["10x10", "12x12"] {
        assert!(share(&two, &[size, "classic", "hard"]) > 20.0, "{size}");
    }
    check_told(&page, "and on smaller boards even fewer do.");
    let without_signs = |size| share(&two, &[size, "classic", "expert"]);
    let sizes = ["4x4", "6x6", "8x8", "10x10", "12x12"];
    assert!(sizes.map(without_signs).is_sorted_by(|a, b| a < b));
    check_told(&page, "and with mixed clues not even one in two hundred.");
    assert!(share(&three, &["6x6", "mixed", "expert"]) < 0.5);
    check_told(
        &page,
        "A harder one exists, but among thousands of puzzles not one came up.",
    );
    let line = ["6x6", "classic"];
    let harder = ["medium", "hard", "expert", "master"];
    assert_eq!(sum(&three, &harder, &line), 0);
    assert!(sum(&three, &["easy"], &line) > 2_000);

    // A request without a difficulty has the cap master, on every board that
    // can have a master puzzle. The page names all boards where most of these
    // attempts reach it.
    check_told(
        &page,
        "On many boards it is a master puzzle more often than not. With two hands that is so from \
         8x8 on with mixed clues, and from 6x6 on with mostly signs. With three hands it is so at \
         both 6x6 and 9x9, with mixed clues as well as with mostly signs.",
    );
    for (table, style, named) in [
        (&two, "mixed", &["8x8", "10x10", "12x12"][..]),
        (&three, "mixed", &["6x6", "9x9"]),
        (&two, "sign-heavy", &["6x6", "8x8", "10x10", "12x12"]),
        (&three, "sign-heavy", &["6x6", "9x9"]),
        (&two, "classic", &[]),
        (&three, "classic", &[]),
    ] {
        let mut sizes = table.column("Size", &[style, "master"]);
        sizes.retain(|size| share(table, &[*size, style, "master"]) > 50.0);
        assert_eq!(sizes, named, "{style}");
    }
}

/// The same for the numbers of the hardest steps in a puzzle, and for what
/// both pages say of the hints after entries of the player.
#[test]
fn the_steps_and_hints_that_the_pages_count_are_in_the_record() {
    let record = record();
    let [two, three] = record.generated.each_ref();
    let page = document("rules.md");

    // Every expert puzzle has one such step at least, so an average below
    // one and a half says that most have no other.
    check_told(
        &page,
        "Most expert puzzles of 4x4 need just one rectangle, and one of 12x12 with mostly signs \
         needs two on average.",
    );
    let texture = Table::find(two, &["Of the tier"]);
    let rectangles = |size, style| -> f64 {
        let cell = texture.cell("Of the tier", &[size, style, "expert"]);
        cell.parse().expect("an average")
    };
    assert!(rectangles("4x4", "mixed") < 1.5);
    assert!(rectangles("4x4", "sign-heavy") < 1.5);
    assert!((rectangles("12x12", "sign-heavy") - 2.0).abs() < 0.1);

    // How often a master puzzle asks, and how long its chains are.
    let [asked_of_two, asked_of_three] =
        [two, three].map(|tables| Table::find(tables, &["Mean", "Most", "None"]));
    check_told(
        &page,
        "Most of those of 6x6 ask \"what if?\" once or twice. One of 12x12 with mostly signs asks \
         ten times on average, and about one of these questions in seventeen takes more than forty \
         steps of reasoning.",
    );
    assert_eq!(
        asked_of_two.column("Style", &["6x6", "master"]),
        ["mixed", "sign-heavy"]
    );
    for style in ["mixed", "sign-heavy"] {
        let shares = ["1", "2"].map(|times| asked_of_two.cell(times, &["6x6", style, "master"]));
        assert!(shares.map(percentage).iter().sum::<f64>() > 50.0, "{style}");
    }
    check_told(
        &page,
        "A master puzzle of 6x6 with mixed clues asks \"what if?\" about six times on average, and \
         one of 9x9 about sixteen times. With mostly signs it is about sixteen times at 9x9 as \
         well, and about one of these questions in ten takes more than twenty steps of reasoning.",
    );
    for (table, size, style, times) in [
        (&asked_of_two, "12x12", "sign-heavy", 10.0),
        (&asked_of_three, "6x6", "mixed", 6.0),
        (&asked_of_three, "9x9", "mixed", 16.0),
        (&asked_of_three, "9x9", "sign-heavy", 16.0),
    ] {
        let mean = table.cell("Mean", &[size, style, "master"]);
        let mean: f64 = mean.parse().expect("an average");
        assert!((mean - times).abs() < 0.1, "{size}, {style}: {mean}");
    }
    let [long_in_two, long_in_three] =
        [two, three].map(|tables| Table::find(tables, &["Difficulty", "Steps", "41 and more"]));
    for (table, size, names, questions) in [
        (&long_in_two, "12x12", &["41 and more"][..], 17.0),
        (&long_in_three, "9x9", &["21–40", "41 and more"], 10.0),
    ] {
        let count = |name| -> u32 {
            let cell = table.cell(name, &[size, "sign-heavy", "master"]);
            cell.parse().expect("a count")
        };
        let long: u32 = names.iter().map(|name| count(name)).sum();
        let found = f64::from(count("Steps")) / f64::from(long);
        assert!((found / questions - 1.0).abs() < 0.1, "{size}: {found}");
    }
    let techniques = document("techniques.md");
    check_told(
        &techniques,
        "on boards of 10x10 and 12x12 with signs, chains of more than forty deductions come up.",
    );
    check_told(
        &techniques,
        "on boards of 9x9 with mostly signs, lengths of more than forty come up.",
    );
    for (table, named) in [
        (
            &long_in_two,
            &[
                ("10x10", "mixed"),
                ("10x10", "sign-heavy"),
                ("12x12", "mixed"),
                ("12x12", "sign-heavy"),
            ][..],
        ),
        (&long_in_three, &[("9x9", "sign-heavy")]),
    ] {
        let sizes = table.column("Size", &["master"]);
        let lines = sizes.into_iter().zip(table.column("Style", &["master"]));
        let longest = table.counts("41 and more", &["master"]);
        let lines = lines.zip(longest).filter(|(_, count)| *count > 0);
        let lines: Vec<_> = lines.map(|(line, _)| line).collect();
        assert_eq!(lines, named);
    }

    // The game with three hands has two tables on hints. With hints alone, and
    // on an expert or a master puzzle also after entries of the player, no hint
    // is harder than the puzzle. A few games on master puzzles have a hint for
    // a board on which the solver has no step. None of the games with entries
    // comes to a board without a hint, and in all of them the player keeps the
    // notes.
    let alone = Table::find(three, &["Notes: as rated", "Notes: above"]);
    let above = alone.counts("Notes: above", &[]);
    assert!(!above.is_empty() && above.iter().all(|games| *games == 0));
    let hints = Table::find(three, &["Entries", "Above", "Last resort", "Stuck"]);
    for rating in ["expert", "master"] {
        let above = hints.counts("Above", &[rating]);
        assert!(!above.is_empty() && above.iter().all(|games| *games == 0));
    }
    check_told(
        &techniques,
        "In a master puzzle, after cells of your own, you can come to a board on which the solver \
         has no step, even with what a hint reads off your notes. That is rare.",
    );
    let last_resort = hints.counts("Last resort", &["expert"]);
    assert!(last_resort.iter().all(|games| *games == 0));
    let last_resort = hints.counts("Last resort", &["master"]);
    assert!(last_resort.iter().any(|games| *games > 0));
    let games = hints.counts("Games", &["master"]);
    let mut lines = last_resort.iter().zip(&games);
    assert!(lines.all(|(last_resort, games)| 100 * last_resort < *games));
    // What such a hint is about, and that it leads on, is held by the tests of
    // the solver in `logic/three/hint/tests.rs`, on boards of such games.
    check_told(
        &techniques,
        "The board and your notes in other cells show that already, by a pair or by a look through \
         one sign or more, as explained",
    );
    check_told(
        &techniques,
        "With that note, and with those of the earlier hints, the hints can go on.",
    );
    check_told(
        &techniques,
        "Keep the notes that the hints ask for. As long as you do, no board without a hint is known \
         in a puzzle that the game makes.",
    );
    assert_eq!(hints.counts("Stuck", &[]).iter().sum::<u32>(), 0);
}

/// The numbers in a text that were measured, as far as they can be told
/// from others: every percentage, every number with a decimal point and
/// every whole number from 100 on. A percentage keeps its sign, and the
/// commas between groups of digits are left out. A smaller whole number is
/// a size, a limit or a length as often as a count, so the few measured ones
/// have a test of their own.
fn measured_numbers(text: &str) -> Vec<String> {
    let mut words = text.split_whitespace().peekable();
    let mut numbers = Vec::new();
    while let Some(word) = words.next() {
        let word = word.trim_matches(|c: char| !c.is_ascii_digit());
        let digits = word.replace(',', "");
        let Ok(number) = digits.parse::<f64>() else {
            continue;
        };
        if words.peek().is_some_and(|next| next.starts_with('%')) {
            numbers.push(format!("{digits} %"));
        } else if digits.contains('.') || number >= 100.0 {
            numbers.push(digits);
        }
    }
    numbers
}

/// The record of the calibration, taken apart. The two games come in the
/// order of [`GAMES`].
struct Record {
    /// The text that is written by hand and belongs to one game: the
    /// sections whose headings name it.
    written: [String; 2],
    /// The generated tables of each game, which stand between its markers.
    generated: [String; 2],
    /// The text about both games: what comes before the first section, and
    /// the sections that name no game.
    shared: String,
}

/// The two games as the record names them: in the headings of its sections,
/// and in the markers around the generated part and the command behind it.
const GAMES: [(&str, &str); 2] = [
    ("The two-hand game: ", "report"),
    ("The three-hand game: ", "report --hands 3"),
];

fn record() -> Record {
    let mut text = document("logic-solver-analysis.md");
    let generated = GAMES.map(|(_, report)| {
        let [begin, end] =
            ["begin", "end"].map(|side| format!("\n<!-- guchopa-analysis {report}: {side} -->\n"));
        let (before, rest) = text.split_once(&begin).expect("the generated part starts");
        let (generated, after) = rest.split_once(&end).expect("the generated part ends");
        let generated = String::from(generated);
        text = format!("{before}\n{after}");
        generated
    });
    let mut written = [String::new(), String::new()];
    let mut shared = String::new();
    let mut games = Vec::new();
    for section in text.split("\n## ") {
        let game = GAMES.iter().position(|(name, _)| section.starts_with(name));
        let part = match game {
            Some(game) => &mut written[game],
            None => &mut shared,
        };
        *part += section;
        part.push('\n');
        games.extend(game);
    }
    // First everything about the one game and then everything about the
    // other.
    assert!(games.is_sorted() && games.contains(&0) && games.contains(&1));
    Record {
        written,
        generated,
        shared,
    }
}

/// Checks that every measured number of a text is in one of the tables,
/// apart from the `others`, each of which has to be there. Returns how many
/// numbers the text has. What stands in a fenced block is no text.
fn check_numbers(text: &str, tables: &[&str], others: &[&str]) -> usize {
    let prose: Vec<&str> = lines(text)
        .filter_map(|(fenced, line)| (!fenced).then_some(line))
        .collect();
    let numbers = measured_numbers(&prose.join("\n"));
    let known: Vec<String> = tables
        .iter()
        .flat_map(|part| measured_numbers(part))
        .collect();
    let unknown: Vec<&String> = numbers
        .iter()
        .filter(|&number| !known.contains(number))
        .filter(|&number| !others.contains(&number.as_str()))
        .collect();
    assert!(unknown.is_empty(), "in no table: {unknown:?}");
    for other in others {
        let used = numbers.iter().any(|number| number == other);
        assert!(used, "{other} is not in the text any more");
    }
    numbers.len()
}

/// The part of a page from one line on and up to another one.
fn between<'a>(page: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = page.split_once(start).expect("the part starts");
    let (part, _) = rest.split_once(end).expect("the part ends");
    part
}

#[test]
fn the_numbers_in_a_text_are_found() {
    assert_eq!(
        measured_numbers("At 6x6, 5 of 1,457 (54.3 %) and 1.8\n% of 99; 0.88, 300."),
        ["1457", "54.3 %", "1.8 %", "0.88", "300"]
    );
}

/// A number of the text can stand in a table by chance or belong to another
/// line of it. What this finds is a number that a new report has moved, and
/// many a slip of the pen, but not every one: the tables have so many
/// percentages that a wrong one is often among them.
#[test]
fn the_numbers_in_the_text_of_the_record_are_in_its_tables() {
    let record = record();
    let [two, three] = record.generated.each_ref().map(String::as_str);

    // The shares of the examples with their standard errors.
    let others = ["10 %", "0.4", "0.5", "0.8", "35 %", "1.5"];
    assert!(check_numbers(&record.written[0], &[two], &others) > 200);
    // The text on three hands compares some of its numbers with those of the
    // other game.
    let of_two_hands = ["7.3 %", "7.0 %", "2.19", "4.15", "10.29"];
    check_numbers(&of_two_hands.join("\n"), &[two], &[]);
    let mut others = vec!["50 %", "0.3", "0.7", "0.9", "1.6", "2.2"];
    others.extend(of_two_hands);
    assert!(check_numbers(&record.written[1], &[three], &others) > 220);
    check_numbers(&record.shared, &[two, three], &[]);
}

/// The READMEs of the solver and of the generator quote tables of the record,
/// and each number is looked up there as one of its text is.
#[test]
fn the_numbers_in_the_readmes_are_in_the_tables_of_the_record() {
    let record = record();
    let [two, three] = record.generated.each_ref().map(String::as_str);

    // The README of the generator quotes the tables on comfort, where the
    // others are differences of two means, and those on the yield.
    let readme = text(&root().join("crates/guchopa-generator/README.md"));
    let comfort = between(&readme, "\n### Comfort\n", "\n`reduce` is ");
    assert!(check_numbers(comfort, &[two], &["0.36", "0.52", "1.94"]) > 40);
    let lists = between(&readme, "\n### The lists of three hands\n", "\n## ");
    assert!(check_numbers(lists, &[three], &[]) > 25);

    // The README of the solver quotes the ratings of the minimal puzzles and
    // the lengths of the what-ifs. The others are the lines that a test of
    // the solver counts.
    let readme = text(&root().join("crates/guchopa-solver/README.md"));
    let two_hands = between(&readme, "\n## Logic solver\n", "\n### What-if\n");
    assert!(check_numbers(two_hands, &[two], &[]) > 15);
    let three_hands = between(&readme, "\n### Three hands\n", "\n#### ");
    let others = ["104712", "494718"];
    assert!(check_numbers(three_hands, &[three], &others) > 20);
}

/// The README of the generator says of both games that the share alone decides
/// what is listed, and which times of the three-hand game show it.
#[test]
fn the_times_decide_no_list_of_the_readme() {
    let record = record();
    let [two, three] = record
        .generated
        .each_ref()
        .map(|tables| Table::find(tables, &["Per puzzle", "The rule", "Listed"]));

    // What is listed takes less time than the rule looks at twice, and what is
    // not listed is too rare, whatever its time. A difficulty that no attempt
    // reaches has none.
    let time = |cell: &str| cell.parse().unwrap_or(f64::INFINITY);
    for table in [&two, &three] {
        for (index, listed) in table.column("Listed", &[]).into_iter().enumerate() {
            let cell = |name| table.column(name, &[])[index];
            let (time, share) = (time(cell("Per puzzle")), percentage(cell("Reached")));
            let line = &table.lines[index];
            match listed {
                "yes" => assert!(share >= 5.0 && time < 320.0, "{line:?}"),
                _ => assert!(share < 5.0, "{line:?}"),
            }
        }
    }

    let readme = text(&root().join("crates/guchopa-generator/README.md"));
    let of_two_hands = between(&readme, "\n### The lists of two hands\n", "\n### ");
    check_told(
        of_two_hands,
        "The share alone decides all of these lists: a difficulty that takes too long for the rule \
         is reached too rarely for it as well.",
    );

    let of_three_hands = between(&readme, "\n### The lists of three hands\n", "\n## ");
    let slowest = three.cell("Per puzzle", &["9x9", "sign-heavy", "master"]);
    let too_long = three.cell("Per puzzle", &["6x6", "mixed", "expert"]);
    let sentence = format!(
        "The shares alone decide what is listed. No difficulty on the lists takes as much as a \
         quarter of the limit on the time: the slowest, a master puzzle of size 9 with many signs, \
         takes {slowest} milliseconds on average. Only an expert puzzle of size 6 in the mixed \
         style would take too long, with {too_long} milliseconds, and it is too rare for the rule \
         as well."
    );
    check_told(of_three_hands, &sentence);
    let listed = three.column("Per puzzle", &["yes"]).into_iter().map(time);
    assert_eq!(listed.fold(0.0, f64::max), time(slowest));
    assert!(4.0 * time(slowest) < 400.0);
    let all = three.column("Per puzzle", &[]).into_iter().map(time);
    let is_long = |time: &f64| time.is_finite() && *time > 320.0;
    assert_eq!(all.filter(is_long).collect::<Vec<_>>(), [time(too_long)]);
    assert!(time(too_long) > 480.0);
}

/// The README of this crate says how many attempts the rule of the capability
/// table asks for where a share is close to its limit, and names the one share
/// that is, which rests on enough of them.
#[test]
fn the_readme_names_the_share_that_is_close_to_the_limit() {
    let record = record();
    let mut close = Vec::new();
    for (hands, tables) in [2, 3].into_iter().zip(&record.generated) {
        let yields = Table::find(tables, &["Reached", "5 % or more"]);
        for (index, share) in yields.column("Reached", &[]).into_iter().enumerate() {
            let line = yields.lines[index][..3].to_vec();
            let attempts = attempts_of(&yields, &line);
            if (4.0..=6.0).contains(&percentage(share)) {
                assert!(attempts >= 3_000, "{hands} hands, {line:?}: {attempts}");
                close.push((hands, line, share, attempts));
            }
        }
    }
    let [(3, line, share, 5_000)] = &close[..] else {
        panic!("not the one share: {close:?}");
    };
    assert_eq!(line[..], ["6x6", "sign-heavy", "expert"]);

    let readme = text(&root().join("crates/guchopa-analysis/README.md"));
    let sentence = format!(
        "from 4 to 6 %, the rule asks for 3,000 attempts or more. One share in the tables of the \
         record is so close to the limit, that of the expert puzzles of 6x6 with many signs in \
         the three-hand game: {share} of 5,000 attempts, which is too few for the list."
    );
    check_told(&readme, &sentence);
}

/// The READMEs of the generator, of the module and of the tool have a table of
/// what is offered, in which a line can be about several sizes and a cell can
/// say *easy to master* for every difficulty.
#[test]
fn the_readmes_list_what_the_generator_offers() {
    let named = |cell: &str| -> Vec<Difficulty> {
        if cell == "easy to master" {
            return Difficulty::ALL.to_vec();
        }
        let of_name = |name| Difficulty::ALL.into_iter().find(|tier| tier.name() == name);
        let tiers = cell.split(", ").map(of_name);
        tiers
            .map(|tier| tier.unwrap_or_else(|| panic!("no list of difficulties: {cell}")))
            .collect()
    };
    let offered: Vec<_> = capabilities()
        .iter()
        .map(|entry| {
            let difficulties = entry.difficulties.to_vec();
            (entry.rules, entry.size, entry.style, difficulties)
        })
        .collect();

    for (name, column, games) in [
        ("guchopa-generator", "Game", ["two hands", "three hands"]),
        ("guchopa-wasm", "Hands", ["2", "3"]),
        ("guchopa-cli", "Hands", ["2", "3"]),
    ] {
        let readme = text(&root().join("crates").join(name).join("README.md"));
        let head = format!(
            "\n| {column} | Size | `mixed` | `sign-heavy` | `classic` |\n|---|---|---|---|---|\n"
        );
        let mut listed = Vec::new();
        for line in between(&readme, &head, "\n\n").lines() {
            let cells: Vec<&str> = line.trim_matches(['|', ' ']).split(" | ").collect();
            let [game, sizes, by_style @ ..] = &cells[..] else {
                panic!("{name}: {line}");
            };
            let game = games.iter().position(|known| known == game);
            let rules = [TWO, THREE][game.unwrap_or_else(|| panic!("{name}: {line}"))];
            assert_eq!(by_style.len(), Style::ALL.len(), "{name}: {line}");
            for size in sizes.split(", ") {
                let size: u8 = size.parse().expect("a size is a number");
                for (style, cell) in Style::ALL.into_iter().zip(by_style) {
                    listed.push((rules, size, style, named(cell)));
                }
            }
        }
        assert_eq!(listed, offered, "{name}");
    }
}

/// The numbers up to fifteen as the documents write them out.
const WORDS: [&str; 16] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "thirteen", "fourteen", "fifteen",
];

/// How many techniques a game has, and how many of them look at one line or
/// are followed by a what-if, is told in words in many places, which a new
/// technique makes untrue.
#[test]
fn the_numbers_of_techniques_are_those_of_the_ladders() {
    let (two, three) = (&Technique::LADDER[..], &Technique::THREE_HAND_LADDER[..]);
    let before = |ladder: &[Technique], next: Technique| {
        let number = ladder.iter().position(|&technique| technique == next);
        WORDS[number.expect("a technique of the game")]
    };
    let followed = |ladder: &[Technique]| {
        let followed = ladder.iter().filter(|technique| technique.is_followed());
        WORDS[followed.count()]
    };
    let [all_two, all_three] = [two, three].map(|ladder| WORDS[ladder.len()]);
    let of_a_line = before(two, Technique::Rectangle);
    let up_to_hard = before(three, Technique::LongLineFit);
    let of_the_board = before(three, Technique::WhatIfShort);
    let [followed_two, followed_three] = [two, three].map(followed);

    let told = [
        (
            "README.md",
            format!("{all_two} with two hands and {all_three} with three, each with a board"),
        ),
        (
            "crates/guchopa-wasm/README.md",
            format!(
                "That of the two-hand game, with {all_two} techniques, stands at the top. That of \
                 the three-hand game, with {all_three}, stands in the entry of the game,"
            ),
        ),
        (
            "crates/guchopa-solver/README.md",
            format!("has an instance of one of the {of_the_board} techniques."),
        ),
        (
            "crates/guchopa-solver/README.md",
            format!("one of the first {up_to_hard} techniques, those up to the hard tier,"),
        ),
        (
            "docs/techniques.md",
            format!("(#two-hands-how-to-read-this-part), with {all_two} techniques;"),
        ),
        (
            "docs/techniques.md",
            format!("(#three-hands-how-to-read-this-part), with {all_three}."),
        ),
        (
            "docs/logic-solver-analysis.md",
            format!("| {all_two} techniques, see [The ladder](#the-ladder) |"),
        ),
        (
            "docs/logic-solver-analysis.md",
            format!("| {all_three} techniques, see [The ladder](#the-ladder-1) |"),
        ),
        (
            "CLAUDE.md",
            format!(
                "`IN_LINE`, the {of_a_line} techniques that look at one line, in the order of the \
                 ladder, and `IN_CHAIN`, the first {followed_two} of them,"
            ),
        ),
        (
            "CLAUDE.md",
            format!("that the {of_a_line} techniques together find every cell"),
        ),
        (
            "CLAUDE.md",
            format!("A change to one of the first {followed_three} techniques,"),
        ),
        (
            "CLAUDE.md",
            format!(
                "The solver applies all {all_two} techniques of the two-hand game and all \
                 {all_three} of the three-hand game."
            ),
        ),
        (
            "CLAUDE.md",
            format!(
                "It explains the {all_two} techniques of the two-hand game and then the \
                 {all_three} of the three-hand game,"
            ),
        ),
    ];
    for (name, sentence) in told {
        check_told(&text(&root().join(name)), &sentence);
    }

    // The sections on the harder techniques say how many come before them,
    // one of them twice.
    let page = document("techniques.md");
    let mut counts = 0;
    for section in page.split("\n### ").skip(1) {
        let words = section.split_whitespace().collect::<Vec<&str>>().join(" ");
        let mut told: Vec<&str> = words.split(" techniques above").collect();
        told.pop();
        if told.is_empty() {
            continue;
        }
        let (number, _) = section.split_once(". ").expect("a number is there");
        let number: usize = number.parse().expect("the heading starts with it");
        let count = format!(" {}", WORDS[number - 1]);
        for above in told {
            assert!(above.ends_with(&count), "{number}: not{count}");
            counts += 1;
        }
    }
    assert!(counts >= 5, "{counts} counts");
}

/// A table of the record: the names of its columns and the cells of its
/// lines.
struct Table<'a> {
    columns: Vec<&'a str>,
    lines: Vec<Vec<&'a str>>,
}

impl<'a> Table<'a> {
    /// The table of a generated part that has all these columns. There has to
    /// be exactly one.
    fn find(generated: &'a str, columns: &[&str]) -> Table<'a> {
        let cells = |line: &'a str| -> Vec<&'a str> {
            let line = line.trim_start_matches("| ").trim_end_matches(" |");
            line.split(" | ").map(str::trim).collect()
        };
        let mut found = generated
            .split("\n\n")
            .filter(|part| part.starts_with("| "))
            .map(|part| {
                let mut lines = part.lines().map(cells);
                let columns = lines.next().expect("a table has a head");
                let lines = lines.skip(1).collect();
                Table { columns, lines }
            })
            .filter(|table| columns.iter().all(|name| table.columns.contains(name)));
        let table = found.next().unwrap_or_else(|| panic!("{columns:?}"));
        assert!(found.next().is_none(), "{columns:?}");
        table
    }

    /// The cells of a column, in the lines that have all of `labels`.
    fn column(&self, name: &str, labels: &[&str]) -> Vec<&'a str> {
        let index = self.columns.iter().position(|column| *column == name);
        let index = index.unwrap_or_else(|| panic!("no column {name}"));
        let of_the_lines = |line: &&Vec<&str>| labels.iter().all(|label| line.contains(label));
        let lines = self.lines.iter().filter(of_the_lines);
        lines.map(|line| line[index]).collect()
    }

    /// The cell of a column in the one line that has all of `labels`.
    fn cell(&self, name: &str, labels: &[&str]) -> &'a str {
        let [cell] = self.column(name, labels)[..] else {
            panic!("{name}, {labels:?}: not one line");
        };
        cell
    }

    /// The counts of a column, in the lines that have all of `labels`.
    fn counts(&self, name: &str, labels: &[&str]) -> Vec<u32> {
        let cells = self.column(name, labels);
        let counts = cells.iter().map(|cell| cell.parse().expect("a count"));
        counts.collect()
    }
}

/// Checks that a text has a sentence, whatever its lines are broken into.
fn check_told(text: &str, sentence: &str) {
    let words = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(sentence), "not told: {sentence}");
}

/// The measured counts below 100 in the text on the two-hand game, each
/// looked up in the very cell that its sentence speaks of.
#[test]
fn the_small_counts_in_the_text_on_two_hands_are_in_their_cells() {
    let record = record();
    let (text, tables) = (&record.written[0], &record.generated[0]);

    // The lengths of the chains that no limit has shaped.
    let lengths = Table::find(tables, &["Above 4", "Longest"]);
    let many = ["8x8", "sign-heavy"];
    let [steps, long, longest] =
        ["Steps", "13–20", "Longest"].map(|name| lengths.cell(name, &many));
    let longer: u32 = ["21–40", "41 and more"]
        .iter()
        .flat_map(|name| lengths.counts(name, &many))
        .sum();
    let largest = lengths.cell("Longest", &["12x12", "sign-heavy"]);
    let sentence = format!(
        "In the minimal puzzles of 8x8 with many signs, {long} of the {steps} what-ifs have 13 to \
         20 deductions and {longer} have more, and the longest has {longest}. At 12x12 it has \
         {largest}."
    );
    check_told(text, &sentence);
    let [at_6, at_8, at_10, at_12] = ["6x6", "8x8", "10x10", "12x12"].map(|size| {
        let of_a_style = |style| lengths.cell("Longest", &[size, style]);
        let count = |cell: &str| cell.parse::<u32>().expect("a count");
        let most = of_a_style("sign-heavy");
        for style in ["mixed", "classic"] {
            assert!(count(of_a_style(style)) < count(most), "{size}, {style}");
        }
        most
    });
    let sentence = format!(
        "The longest in the minimal puzzles has {at_6} deductions at 6x6, {at_8} at 8x8, {at_10} \
         at 10x10 and {at_12} at 12x12, always in a puzzle with many signs."
    );
    check_told(text, &sentence);

    // The cells that a chain fills: the least and the most, as in `(4–8)`.
    let chains = Table::find(tables, &["Deductions", "4x4"]);
    let range = |deductions: &str| {
        let (_, range) = chains
            .cell("12x12", &[deductions])
            .split_once(" (")
            .expect("the range is there");
        let range = range.trim_end_matches(')').split_once('–');
        range.expect("a range has two ends")
    };
    let ((least_4, most_4), (least_8, most_8)) = (range("1–4"), range("5–8"));
    let sentence = format!(
        "At 12x12 a chain of 1 to 4 deductions fills between {least_4} and {most_4} cells, and \
         one of 5 to 8 between {least_8} and {most_8}."
    );
    check_told(text, &sentence);

    // How far the master puzzles that are made spread.
    let puzzles = Table::find(tables, &["Mean", "Most", "None"]);
    let made = |name, size, style| puzzles.cell(name, &[size, style, "master"]);
    let [single_6, most_6] = ["1", "Most"].map(|name| made(name, "6x6", "mixed"));
    let [single_12, many_12, most_12] =
        ["1", "13 and more", "Most"].map(|name| made(name, "12x12", "mixed"));
    let sentence = format!(
        "At 6x6 with mixed clues, {single_6} of them need a single what-if, and none in the \
         sample needs more than {most_6}. At 12x12 with mixed clues {single_12} need a single one \
         and {many_12} need 13 or more, and the most is {most_12}."
    );
    check_told(text, &sentence);
    let [at_6, at_8, at_10, at_12] =
        ["6x6", "8x8", "10x10", "12x12"].map(|size| made("Mean", size, "mixed"));
    let sentence = format!(
        "with mixed clues it is {at_6} at 6x6, {at_8} at 8x8, {at_10} at 10x10 and {at_12} at \
         12x12."
    );
    check_told(text, &sentence);
    let [mixed_6, mixed_12] = ["6x6", "12x12"].map(|size| made("Longest", size, "mixed"));
    let sentence = format!(
        "The longest in these puzzles has {mixed_6} deductions at 6x6 and {mixed_12} at 12x12, \
         and with many signs it has {} there. Without signs a master puzzle needs fewer what-ifs, \
         {} on average at 12x12, and no chain is longer than {}. At 4x4 every one has a single \
         what-if.",
        made("Longest", "12x12", "sign-heavy"),
        made("Mean", "12x12", "classic"),
        made("Longest", "12x12", "classic"),
    );
    check_told(text, &sentence);
    let without_signs = puzzles.counts("Longest", &["classic", "master"]);
    let longest = without_signs.iter().max().expect("there are lines");
    assert_eq!(longest.to_string(), made("Longest", "12x12", "classic"));
    assert_eq!(puzzles.column("1", &["4x4", "master"]), ["100.0 %"]);
    check_told(
        text,
        "a puzzle with a single short one and a puzzle with more than thirty of any length have \
         the same rating.",
    );
    let most = puzzles.counts("Most", &["master"]).into_iter().max();
    assert!((31..40).contains(&most.expect("there are lines")));
    let [at_8, at_10, at_12] =
        ["8x8", "10x10", "12x12"].map(|size| made("13 and more", size, "mixed"));
    let sentence = format!(
        "With mixed clues, {at_8} of these puzzles need 13 or more at 8x8, {at_10} at 10x10 and \
         {at_12} at 12x12."
    );
    check_told(text, &sentence);

    // What the bounds of before would keep.
    let limits = Table::find(tables, &["What-ifs", "Reached", "Mean"]);
    let reached = |size, style, number| limits.cell("Reached", &[size, style, number]);
    let both = |size, style| {
        ["at most 3 short ones", "any number of any length"]
            .map(|bound| reached(size, style, bound))
    };
    let [bound_6, free_6] = both("6x6", "sign-heavy");
    let [bound_8, free_8] = both("8x8", "sign-heavy");
    let [bound_12, free_12] = both("12x12", "mixed");
    let sentence = format!(
        "At 6x6 with many signs {bound_6} of them give a master puzzle with these bounds and \
         {free_6} without any, at 8x8 with many signs it is {bound_8} and {free_8}, and at 12x12 \
         with mixed clues {bound_12} and {free_12}."
    );
    check_told(text, &sentence);
    check_told(text, "On every line the bounds cost attempts.");
    let bound = limits.column("Reached", &["at most 3 short ones"]);
    let free = limits.column("Reached", &["any number of any length"]);
    assert_eq!(bound.len(), 12);
    for (bound, free) in bound.into_iter().zip(free) {
        assert!(percent(bound) < percent(free), "{bound}, {free}");
    }
    let sentence = format!(
        "At 12x12 with mixed clues {} of the attempts reach the difficulty when one what-if is \
         allowed, and without a bound only {} of the master puzzles have a single one:",
        reached("12x12", "mixed", "at most 1"),
        limits.cell("1", &["12x12", "mixed", "any number of any length"]),
    );
    check_told(text, &sentence);

    // The limit of before on the length, on the line where it costs most.
    let up_to = Table::find(tables, &["Up to 4", "Up to 12", "Any"]);
    let labels = ["8x8", "sign-heavy"];
    let [limited, free] = ["Up to 12", "Any"].map(|name| up_to.cell(name, &labels));
    let sentence = format!(
        "The difference is largest at 8x8 with many signs, where {limited} of the attempts would \
         give a master puzzle with that limit instead of {free}."
    );
    check_told(text, &sentence);
    let costs = |name| up_to.column(name, &[]).into_iter().map(percent);
    let costs = costs("Any").zip(costs("Up to 12"));
    let most = costs
        .map(|(free, limited)| free - limited)
        .fold(0.0, f64::max);
    assert!((most - (percent(free) - percent(limited))).abs() < 1e-9);

    // A rating that comes up although the list of the boards lacks it.
    let yields = Table::find(tables, &["Reached", "5 % or more"]);
    let labels = ["12x12", "classic", "master"];
    let expert = yields.cell("expert", &labels);
    let sentence = format!(
        "At 12x12 without signs, {expert} of the 3,000 attempts under the cap master are expert \
         puzzles."
    );
    check_told(text, &sentence);
    assert_eq!(attempts_of(&yields, &labels), 3_000);
}

/// The text on comfort says that a random order of play meets a board with a
/// single place to look the more often the larger the board is, and names the
/// one line on which that ends.
#[test]
fn the_shares_of_the_random_orders_grow_as_the_text_says() {
    let record = record();
    let (text, tables) = (&record.written[0], &record.generated[0]);

    let orders = Table::find(tables, &["Orders", "Boards per order"]);
    let mut ends = Vec::new();
    for style in ["mixed", "sign-heavy", "classic"] {
        for difficulty in ["easy", "medium"] {
            let of_these = |name| orders.column(name, &[style, difficulty, "with"]);
            let (sizes, shares) = (of_these("Size"), of_these("Orders"));
            for larger in 1..sizes.len() {
                if percent(shares[larger]) <= percent(shares[larger - 1]) {
                    ends.push([sizes[larger], style, difficulty]);
                }
            }
        }
    }
    assert_eq!(ends, [["12x12", "mixed", "easy"]]);
    let of = |size: &str, style: &str| orders.cell("Orders", &[size, style, "easy", "with"]);
    let [at_8, at_10, at_12] = ["8x8", "10x10", "12x12"].map(|size| of(size, "sign-heavy"));
    let sentence = format!(
        "with many signs it is {at_8} of them at 8x8, {at_10} at 10x10 and {at_12} at 12x12. Only \
         with mixed clues does the share stop growing at 10x10, with {} there and {} at 12x12.",
        of("10x10", "mixed"),
        of("12x12", "mixed")
    );
    check_told(text, &sentence);
}

/// The number of the attempts in a line of the table on the yield.
fn attempts_of(yields: &Table<'_>, labels: &[&str]) -> u32 {
    let ratings = ["easy", "medium", "hard", "expert", "master"];
    let counts = ratings.map(|rating| yields.counts(rating, labels));
    counts.concat().iter().sum()
}

/// The share in a cell like `5.8 %`.
fn percent(share: &str) -> f64 {
    let share = share.strip_suffix(" %").expect("a share");
    share.parse().expect("a number")
}

/// The text on the rule names the lines of the capability table that come
/// closest to its limit, and the lines of master puzzles that stay below it. A
/// share of any line is in the tables, so nothing else tells whether it is one
/// of these.
#[test]
fn the_fewest_master_puzzles_are_where_the_text_says() {
    let record = record();
    let (text, tables) = (&record.written[0], &record.generated[0]);
    // The two lines, as the tables label them.
    let few = [
        ["4x4", "sign-heavy", "master"],
        ["8x8", "classic", "master"],
    ];

    let yields = Table::find(tables, &["Reached", "5 % or more"]);
    let close: Vec<_> = yields
        .lines
        .iter()
        .filter(|line| line.contains(&"yes") && percent(line[3]) < 10.0)
        .map(|line| [line[0], line[1], line[2]])
        .collect();
    assert_eq!(
        yields.columns[..4],
        ["Size", "Style", "Difficulty", "Reached"]
    );
    assert_eq!(close, few);
    let [share_4, share_8] = few.map(|labels| yields.cell("Reached", &labels));
    let sentence = format!(
        "**The two listed lines with the lowest shares** are the master puzzles of 4x4 with many \
         signs, with {share_4}, and those of 8x8 without signs, with {share_8}."
    );
    check_told(text, &sentence);
    assert_eq!(
        few.map(|labels| attempts_of(&yields, &labels)),
        [5_000, 1_000]
    );
    let [first, second] = few.map(|labels| yields.cell("master", &labels));
    let sentence = format!(
        "For the first that is {first} of 5,000 attempts. For the second it is {second} of 1,000,"
    );
    check_told(text, &sentence);
    // What the rule calls close ends at 6 %.
    let sentence =
        "Neither is as close to the limit as the rule means when it asks for more attempts.";
    check_told(text, sentence);
    assert!([share_4, share_8].iter().all(|share| percent(share) > 6.0));
    let [[mean_4, most_4], [mean_8, most_8]] =
        few.map(|labels| ["Attempts", "Most"].map(|name| yields.cell(name, &labels)));
    let sentence = format!(
        "They are also the lines with the most attempts for a puzzle, {mean_4} and {mean_8} on \
         average, and {most_4} and {most_8} at most in the sample."
    );
    check_told(text, &sentence);
    for (name, fewest) in [("Attempts", [mean_4, mean_8]), ("Most", [most_4, most_8])] {
        let number = |cell: &str| cell.parse::<f64>().expect("a number");
        let [first, second] = fewest.map(number);
        let listed = yields.column(name, &["yes"]);
        let more = |cell: &&&str| number(cell) >= first.min(second);
        assert_eq!(listed.iter().filter(more).count(), 2, "{name}");
    }

    // The lines that master puzzles without bounds leave below the rule.
    let lines = yields.lines.iter().filter(|line| line[2] == "master");
    let below: Vec<_> = lines
        .filter(|line| percent(line[3]) < 5.0)
        .map(|line| [line[0], line[1]])
        .collect();
    assert_eq!(
        below,
        [["4x4", "mixed"], ["4x4", "classic"], ["6x6", "classic"]]
    );
    let sentence = format!(
        "The lines that were below the rule are still below it: those of 4x4 with mixed clues, \
         with {}, of 4x4 without signs, where no attempt gives one, and of 6x6 without signs, \
         with {}.",
        yields.cell("Reached", &["4x4", "mixed", "master"]),
        yields.cell("Reached", &["6x6", "classic", "master"]),
    );
    check_told(text, &sentence);
    assert_eq!(yields.counts("master", &["4x4", "classic", "master"]), [0]);
}

/// The same for the text on the three-hand game, and the table that is
/// written by hand there.
#[test]
fn the_small_counts_in_the_text_on_three_hands_are_in_their_cells() {
    let record = record();
    let (text, tables) = (&record.written[1], &record.generated[1]);

    // The what-ifs in a master puzzle that is made.
    let puzzles = Table::find(tables, &["Mean", "Most", "None"]);
    let made = |name, size, style| puzzles.cell(name, &[size, style, "master"]);
    let sentence = format!(
        "A master puzzle of 6x6 needs {} on average with mixed clues and {} with many signs. At \
         9x9 it is {} and {}, with {} and {} at most in the sample, and about two puzzles in \
         three need 13 or more ({} and {}). Without signs the average is {} and the most is {}.",
        made("Mean", "6x6", "mixed"),
        made("Mean", "6x6", "sign-heavy"),
        made("Mean", "9x9", "mixed"),
        made("Mean", "9x9", "sign-heavy"),
        made("Most", "9x9", "mixed"),
        made("Most", "9x9", "sign-heavy"),
        made("13 and more", "9x9", "mixed"),
        made("13 and more", "9x9", "sign-heavy"),
        made("Mean", "9x9", "classic"),
        made("Most", "9x9", "classic"),
    );
    check_told(text, &sentence);
    let sentence = format!(
        "With mixed clues a single what-if is enough for {} of the puzzles of 6x6 and for {} of \
         those of 9x9. The longest what-if of these puzzles has a length of {} at 6x6 with mixed \
         clues and of {} with many signs, and at 9x9 of {}, {} and, without signs, {}.",
        made("1", "6x6", "mixed"),
        made("1", "9x9", "mixed"),
        made("Longest", "6x6", "mixed"),
        made("Longest", "6x6", "sign-heavy"),
        made("Longest", "9x9", "mixed"),
        made("Longest", "9x9", "sign-heavy"),
        made("Longest", "9x9", "classic"),
    );
    check_told(text, &sentence);

    // The attempts for one, without a bound on what it may ask and with some.
    let limits = Table::find(tables, &["What-ifs", "Reached", "Mean"]);
    let bounds = [
        "any number of any length",
        "at most 3",
        "at most 2",
        "at most 1",
        "at most 3 short ones",
    ];
    let head = "| Attempts that give a master puzzle |";
    check_told(text, &format!("{head} {} |", bounds.join(" | ")));
    let lines = [
        ("6x6", "mixed", "mixed clues"),
        ("6x6", "sign-heavy", "many signs"),
        ("9x9", "mixed", "mixed clues"),
        ("9x9", "sign-heavy", "many signs"),
        ("9x9", "classic", "without signs"),
    ];
    for (size, style, clues) in lines {
        let shares = bounds.map(|bound| limits.cell("Reached", &[size, style, bound]));
        assert!(shares.iter().all(|share| percent(share) >= 5.0));
        let line = format!("| {size}, {clues} | {} |", shares.join(" | "));
        check_told(text, &line);
    }
    let of_a_bound = limits.column("Reached", &["at most 3 short ones"]);
    assert_eq!(of_a_bound.len(), lines.len());

    // What the text compares with the other game.
    let of_two_hands = Table::find(&record.generated[0], &["Mean", "Most", "None"]);
    let [small, middle, large] =
        ["6x6", "8x8", "12x12"].map(|size| of_two_hands.cell("Mean", &[size, "mixed", "master"]));
    let sentence = format!(
        "In the two-hand game the average with mixed clues is {small} at 6x6, {middle} at 8x8 and \
         {large} at 12x12."
    );
    check_told(text, &sentence);
    let of_two_hands = Table::find(&record.generated[0], &["A line decides"]);
    let [mixed, many] =
        ["mixed", "sign-heavy"].map(|style| of_two_hands.cell("Share", &["8x8", style, "master"]));
    let sentence = format!("it is so at {mixed} and {many} of the what-ifs of 8x8.");
    check_told(text, &sentence);

    // The attempts for a puzzle of the narrow lines.
    let yields = Table::find(tables, &["Reached", "5 % or more"]);
    let attempts = |labels: [&str; 3]| ["Attempts", "Most"].map(|name| yields.cell(name, &labels));
    let [mean, most] = attempts(["9x9", "mixed", "expert"]);
    let sentence = format!("takes {mean} attempts on average and took {most} at most,");
    check_told(text, &sentence);
    let [mean, most] = attempts(["9x9", "classic", "master"]);
    let sentence = format!(
        "They also take the most attempts on average, {mean}, and took {most} at most in the \
         sample."
    );
    check_told(text, &sentence);

    let number = |cell: &str| cell.parse::<f64>().expect("a number");
    let averages = yields.column("Attempts", &["yes"]).into_iter().map(number);
    assert_eq!(averages.fold(0.0, f64::max), number(mean));

    // The ratings of the puzzles that are made without a difficulty.
    let labels = ["6x6", "mixed", "master"];
    let [easy, medium, hard, expert, master] =
        ["easy", "medium", "hard", "expert", "master"].map(|rating| yields.cell(rating, &labels));
    let sentence = format!(
        "Of 5,000 such attempts at 6x6 with mixed clues, {master} are master puzzles, {expert} \
         expert, {hard} hard, {medium} medium and {easy} easy."
    );
    check_told(text, &sentence);
    assert_eq!(attempts_of(&yields, &labels), 5_000);
    let labels = ["9x9", "classic", "master"];
    let expert = yields.cell("expert", &labels);
    let sentence = format!("at 9x9 without signs for {expert} of 3,000 attempts.");
    check_told(text, &sentence);
    assert_eq!(attempts_of(&yields, &labels), 3_000);
    let comfort = Table::find(tables, &["Not comfortable"]);
    let [medium, easy, other] = [
        ["6x6", "mixed", "medium"],
        ["6x6", "mixed", "easy"],
        ["9x9", "classic", "easy"],
    ]
    .map(|labels| comfort.cell("Puzzles", &labels));
    let not = comfort.cell("Not comfortable", &["9x9", "classic", "easy"]);
    let sentence = format!(
        "{medium} are rated medium and {easy} easy, and not one of them is comfortable. At 9x9 \
         without signs {other} are easy, and {not} of these are not comfortable."
    );
    check_told(text, &sentence);
    let not = comfort.column("Not comfortable", &["6x6", "mixed"]);
    assert_eq!(not, ["100.0 %"; 2]);

    // The games with hints alone, on the notes and from the filled cells.
    let hints = Table::find(tables, &["Cells: stuck"]);
    assert_eq!(hints.lines.len(), 12);
    assert_eq!(hints.column("Notes: as rated", &[]), ["100.0 %"; 12]);
    assert_eq!(hints.counts("Notes: above", &[]), [0; 12]);
    check_told(text, "in all twelve lines of the table");
    assert_eq!(hints.counts("Games", &[]), [1000; 12]);
    let stuck = |size, style| hints.cell("Cells: stuck", &[size, style, "master"]);
    let [many_9, mixed_9, many_6] = [
        ("9x9", "sign-heavy"),
        ("9x9", "mixed"),
        ("6x6", "sign-heavy"),
    ]
    .map(|(size, style)| stuck(size, style));
    let sentence = format!(
        "Some games from the filled cells alone even come to a board on which the solver has no \
         step: {many_9} of 1,000 on the master puzzles of 9x9 with many signs, {mixed_9} with \
         mixed clues, and {many_6} on those of 6x6 with many signs."
    );
    check_told(text, &sentence);
    let told = [many_9, mixed_9, many_6].map(|cell| cell.parse::<u32>().expect("a count"));
    let all: u32 = hints.counts("Cells: stuck", &[]).iter().sum();
    assert_eq!(told.iter().sum::<u32>(), all, "the other lines have none");

    // The games with entries of the player: no hint above the rating, and no
    // board without one.
    let games = Table::find(tables, &["Entries", "Last resort"]);
    assert_eq!(games.counts("Games", &[]), [10_000; 21]);
    assert_eq!(games.counts("Above", &[]), [0; 21]);
    check_told(
        text,
        "On the expert puzzles no hint was of a higher tier than the rating.",
    );
    assert_eq!(games.counts("Stuck", &[]), [0; 21]);
    check_told(text, "And no game of the table ended without a hint.");
    check_told(
        &record.written[0],
        "**With two hands, no board without a hint is known on a puzzle with a rating.** With \
         three hands the solver can be without a step on such a board.",
    );

    // The hints of last resort.
    let entries = ["5 %", "15 %", "30 %"];
    let last = |size, style| {
        entries.map(|share| games.cell("Last resort", &[size, style, "master", share]))
    };
    let [many, mixed] = ["sign-heavy", "mixed"].map(|style| last("9x9", style));
    let sentence = format!(
        "Of 10,000 games on master puzzles of 9x9 with many signs, {}, {} and {} had such a hint, \
         with entries of the player on 5 %, 15 % and 30 % of the turns. With mixed clues it was \
         in {}, {} and {} of them, and at 6x6 in a single one, with many signs and entries on 5 % \
         of the turns. The other lines have none.",
        many[0], many[1], many[2], mixed[0], mixed[1], mixed[2]
    );
    check_told(text, &sentence);
    assert_eq!(last("6x6", "sign-heavy"), ["1", "0", "0"]);
    let told = [many, mixed].concat();
    let told: u32 = told
        .iter()
        .map(|cell| cell.parse::<u32>().expect("a count"))
        .sum();
    let all: u32 = games.counts("Last resort", &[]).iter().sum();
    assert_eq!(told + 1, all, "the other lines have none");

    // The rare steps of the easy tier.
    let rungs = Table::find(tables, &["Not easy"]);
    let [mixed, many] = ["mixed", "sign-heavy"].map(|style| rungs.cell("Steps", &["6x6", style]));
    let sentence = format!(
        "the easy puzzles of 6x6 have {mixed} steps of `last-place` with mixed clues and {many} \
         with many signs."
    );
    check_told(text, &sentence);
}

/// The tables of the record are far too slow to be made here. What can be
/// checked is that they are those of this version of the generator, which
/// a change that moves a puzzle or a rating raises, and of this ladder.
#[test]
fn the_record_of_the_calibration_is_that_of_this_engine() {
    let version = format!("with version {GENERATOR_VERSION} of the generator");
    let record = record();
    // The text names the version twice by hand, once with the one before it.
    // Only the numbers are held, with the words next to them: the section on
    // the seeds is written anew for every version and keeps these words.
    let before = GENERATOR_VERSION - 1;
    for sentence in [
        format!("| that of version {GENERATOR_VERSION} of the generator | `GENERATOR_VERSION` in"),
        format!("It is {GENERATOR_VERSION} since "),
        format!(" in version {before}:"),
    ] {
        check_told(&record.written[0], &sentence);
    }
    check_told(
        &record.shared,
        "Make the tables of both games again, also when only one has changed, because both parts \
         name the version.",
    );
    for (generated, (_, report)) in record.generated.iter().zip(GAMES) {
        let words = generated.split_whitespace().collect::<Vec<&str>>();
        assert!(words.join(" ").contains(&version), "{version}");

        // The whole report of the game, the times included.
        let command = format!("\ncargo run --release -p guchopa-analysis -- {report} --times");
        assert!(generated.contains(&command), "{command}");

        let output = Command::new(env!("CARGO_BIN_EXE_guchopa-analysis"))
            .args(report.split(' '))
            .arg("ladder")
            .output()
            .expect("the program starts");
        let report = String::from_utf8(output.stdout).expect("the report is text");
        let ladder = report.find("### The ladder").expect("the part is there");
        assert!(generated.contains(report[ladder..].trim_end()), "{report}");
    }
}

/// The tables of the decisions name the files in which each one is set, and
/// often what to look for there. Three things are checked here: that each of
/// these files is there in some crate, whichever one the cell names; that
/// each name in the columns *Decision* and *Set in*, as it is or in
/// capitals, and of `A::b` only the `b`, stands in one of the files of its
/// row; and that a name which is no technique is defined in one of them, as
/// a constant or as a function. In which of the files that is, and whether
/// the decision is made there, a reader of the code has to see.
#[test]
fn the_places_that_the_decisions_name_are_there() {
    let entries = fs::read_dir(root().join("crates")).expect("the directory is there");
    let crates: Vec<PathBuf> = entries
        .map(|entry| entry.expect("the entry can be read").path().join("src"))
        .collect();
    let code = |cell: &str| -> Vec<String> {
        let quoted = cell.split('`').skip(1).step_by(2);
        quoted.map(String::from).collect()
    };
    for written in &record().written {
        let head = "\n| Decision | As it is | Set in | What carries it |\n|---|---|---|---|\n";
        let table = between(written, head, "\n\n");
        assert!(table.lines().count() > 10);
        let mut sources = Vec::new();
        for line in table.lines() {
            let cells: Vec<&str> = line.trim_matches(['|', ' ']).split(" | ").collect();
            let [decision, _, place, _] = cells[..] else {
                panic!("not four cells: {line}");
            };
            let (files, names): (Vec<String>, Vec<String>) = code(place)
                .into_iter()
                .partition(|name| name.ends_with(".rs"));
            // *The same* are the files of the line above.
            if files.is_empty() {
                assert!(place.starts_with("the same"), "{line}");
            } else {
                sources.clear();
            }
            for file in &files {
                let paths = crates.iter().map(|source| source.join(file));
                let found = sources.len();
                sources.extend(paths.filter(|path| path.is_file()).map(|path| text(&path)));
                assert!(sources.len() > found, "no {file}: {line}");
            }
            // A limit is a field of the configuration in the text and a
            // constant in the code, and `A::b` is a `b` there.
            for name in names.iter().chain(&code(decision)) {
                let name = name.rsplit("::").next().expect("a name has a last part");
                let constant = name.to_uppercase();
                let mut words = sources.iter().flat_map(|source| {
                    source.split(|c: char| !(c.is_alphanumeric() || "_-".contains(c)))
                });
                let is_there = words.any(|word| word == name || word == constant);
                assert!(is_there, "no {name}: {line}");
                let is_technique = Technique::ALL.iter().any(|one| one.to_string() == name);
                let is_defined = sources.iter().any(|source| {
                    let constant = format!("const {constant}:");
                    source.contains(&constant) || source.contains(&format!("fn {name}("))
                });
                assert!(is_technique || is_defined, "not defined: {name}: {line}");
            }
        }
    }
}

/// The address of a heading on a page, as the web pages of repositories
/// make it: small letters, a hyphen for every space, and no other sign.
/// [`anchors`] tells what happens to equal headings.
fn anchor(heading: &str) -> String {
    let kept = heading.chars().filter_map(|c| match c {
        ' ' | '-' => Some('-'),
        '_' => Some('_'),
        c if c.is_alphanumeric() => Some(c),
        _ => None,
    });
    kept.collect::<String>().to_lowercase()
}

/// The addresses of all headings of a page. Where several headings are
/// equal, the first one has the plain address, and a number from 1 on
/// follows that of each further one.
fn anchors(page: &str) -> Vec<String> {
    let mut plain = Vec::new();
    let mut anchors = Vec::new();
    for (_, line) in lines(page).filter(|(fenced, _)| !fenced) {
        let title = line.trim_start_matches('#');
        if title.len() == line.len() {
            continue;
        }
        let anchor = anchor(title.trim());
        anchors.push(
            match plain.iter().filter(|&other| *other == anchor).count() {
                0 => anchor.clone(),
                earlier => format!("{anchor}-{earlier}"),
            },
        );
        plain.push(anchor);
    }
    anchors
}

#[test]
fn equal_headings_of_a_page_have_addresses_of_their_own() {
    let page =
        "# A page\n## What-ifs\n```\n## What-ifs\n```\n### What-ifs\n## `x`, or not\n## What-ifs";
    assert_eq!(
        anchors(page),
        ["a-page", "what-ifs", "what-ifs-1", "x-or-not", "what-ifs-2"]
    );
}

#[test]
fn every_relative_link_of_the_documents_leads_somewhere() {
    let root = root();
    let mut documents = vec![root.join("README.md")];
    for directory in ["docs", "crates", "packages"] {
        let entries = fs::read_dir(root.join(directory)).expect("the directory is there");
        for entry in entries {
            let path = entry.expect("the entry can be read").path();
            let page = if path.is_dir() {
                path.join("README.md")
            } else {
                path
            };
            if page.extension().is_some_and(|extension| extension == "md") && page.is_file() {
                documents.push(page);
            }
        }
    }
    documents.sort();
    assert!(documents.len() > 10, "{documents:?}");

    let mut followed = 0;
    for page in &documents {
        let content = text(page);
        let prose: Vec<&str> = lines(&content)
            .filter_map(|(fenced, line)| (!fenced).then_some(line))
            .collect();
        for target in prose.join("\n").split("](").skip(1) {
            let (target, _) = target.split_once(')').expect("the link ends");
            if target.contains("://") {
                continue;
            }
            let (path, heading) = target.split_once('#').unwrap_or((target, ""));
            let path = if path.is_empty() {
                page.clone()
            } else {
                page.parent().expect("a file has a directory").join(path)
            };
            assert!(path.exists(), "{}: {target}", page.display());
            if !heading.is_empty() {
                let anchors = anchors(&text(&path));
                assert!(
                    anchors.iter().any(|anchor| anchor == heading),
                    "{}: {target}",
                    page.display()
                );
            }
            followed += 1;
        }
    }
    assert!(followed > 20, "{followed} links");
}

//! A board for every technique, with the step that comes first on it.

use guchopa_core::Puzzle;
use guchopa_solver::logic::verify::{first_step, verify_step};
use guchopa_solver::logic::{LogicConfig, LogicSolver, Step, Technique};
use serde_json::Value;

use super::KNOWN;

/// The boards: each has a name, a drawing, whose givens are the placed
/// cells, and the first step as the JSON of the engine contract, on one
/// line.
const EXAMPLES: &str = include_str!("examples.txt");

struct Example {
    name: &'static str,
    puzzle: Puzzle,
    json: &'static str,
}

fn examples() -> impl Iterator<Item = Example> {
    EXAMPLES.split("# ").skip(1).map(|part| {
        let (name, rest) = part.split_once('\n').expect("a name and a board");
        let (drawing, json) = rest
            .trim_end()
            .rsplit_once('\n')
            .expect("a board and a step");
        Example {
            name,
            puzzle: drawing.parse().expect("the drawing is a puzzle"),
            json,
        }
    })
}

#[test]
fn every_example_has_the_step_that_is_written_down_for_it() {
    let solver = LogicSolver::default();
    let config = LogicConfig::default();
    let mut seen = [0; Technique::THREE_HAND_LADDER.len()];
    for Example { name, puzzle, json } in examples() {
        let placed = puzzle.givens();
        let found = solver.next_step(&puzzle, placed).unwrap();
        assert_eq!(first_step(&puzzle, placed, &config), found, "{name}");

        let value: Value = serde_json::from_str(json).unwrap();
        let mut names = Technique::THREE_HAND_LADDER.iter().map(|rung| rung.name());
        let rung = names.position(|name| value["technique"] == *name);
        let rung = rung.expect("a technique of the ladder");
        seen[rung] += 1;
        if rung >= KNOWN {
            // None of the techniques that the solver knows helps there.
            assert_eq!(found, None, "{name}");
            continue;
        }
        let found = found.unwrap_or_else(|| panic!("{name}: no step"));
        assert_eq!(serde_json::to_string(&found).unwrap(), json, "{name}");
        let read: Step = serde_json::from_str(json).unwrap();
        assert_eq!(read, found, "{name}");
        assert_eq!(
            verify_step(&puzzle, placed, &found, &config),
            Ok(()),
            "{name}"
        );
    }
    // There is an example of every technique.
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

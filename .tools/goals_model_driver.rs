//! Test-only line protocol around the actual production evaluator.
#[path = "../src/spymouse_goals_model.rs"]
mod model;
use model::{evaluate, Condition, DisplayState, Goal, Snapshot};
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let values: Vec<i32> = line.unwrap().split_whitespace().map(|v| v.parse().unwrap()).collect();
        assert_eq!(values.len(), 7);
        let goal = Goal {
            first: Condition { kind: values[0], threshold: values[1] },
            second: (values[2] != -1).then_some(Condition { kind: values[2], threshold: values[3] }),
        };
        let snapshot = Snapshot {
            elapsed_ms: Some(values[4]), score: Some(values[5]), won: true,
            disqualified: false, metrics: [Some(values[6]); 30],
        };
        println!("{}", match evaluate(goal, &snapshot) {
            DisplayState::Achieved => 1, DisplayState::Failed => 0, DisplayState::Pending => -1,
        });
    }
}

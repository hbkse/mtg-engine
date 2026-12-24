//! A puzzle file: a saved `GameState`
//! and its stored solutions (lines of the player's steps from the start).

use mtg_engine_core::GameState;
use serde::Deserialize;

use crate::play::{LineStep, OPP, Refused, settle};

#[derive(Clone, Debug)]
pub struct Puzzle {
    pub title: Option<String>,
    /// The saved state, loaded with the registry's current cards.
    pub state: GameState,
    pub solutions: Vec<Vec<LineStep>>,
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    title: Option<String>,
    state: serde_json::Value,
    #[serde(default)]
    solutions: Option<Vec<Vec<serde_json::Value>>>,
    #[serde(default)]
    solution: Option<Vec<serde_json::Value>>,
}

impl Puzzle {
    /// Parses a puzzle file. The state was saved by some engine revision;
    /// it loads with the engine's promise that old saves load
    /// (`saved_cards`), or fails with serde's reason.
    pub fn from_json(text: &str) -> Result<Puzzle, String> {
        let f: File = serde_json::from_str(text).map_err(|e| format!("puzzle file: {e}"))?;
        let state: GameState =
            serde_json::from_value(f.state).map_err(|e| format!("state doesn't load: {e}"))?;
        let lines = f
            .solutions
            .or(f.solution.map(|s| vec![s]))
            .unwrap_or_default();
        let mut solutions = vec![];
        for (i, line) in lines.into_iter().enumerate() {
            let mut steps = vec![];
            for (j, step) in line.into_iter().enumerate() {
                steps.push(serde_json::from_value::<LineStep>(step).map_err(|e| {
                    format!("solution {} step {}: not an action: {e}", i + 1, j + 1)
                })?);
            }
            solutions.push(steps);
        }
        Ok(Puzzle {
            title: f.title,
            state,
            solutions,
        })
    }

    /// The starting position: the saved state, settled.
    pub fn start(&self) -> Result<GameState, Refused> {
        settle(self.state.clone())
    }
}

/// How a line wins: what the opponent lost by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum WinKind {
    /// Rule 704.5a: 0 or less life.
    Life,
    /// Rule 704.5c: ten or more poison counters.
    Poison,
    /// Rule 704.5b: drew from an empty library (their library is empty).
    Mill,
    /// Any other way (an effect saying they lose, or you win).
    Other,
}

impl WinKind {
    /// What the opponent lost by in `end`, a state the player has won.
    pub fn of(end: &GameState) -> WinKind {
        let opp = end.player(OPP);
        if opp.life <= 0 {
            WinKind::Life
        } else if opp.poison() >= 10 {
            WinKind::Poison
        } else if opp.library.is_empty() {
            WinKind::Mill
        } else {
            WinKind::Other
        }
    }
}

impl Puzzle {
    /// How the stored solutions win (each that replays to a win).
    pub fn win_kinds(&self) -> std::collections::BTreeSet<WinKind> {
        let Ok(start) = self.start() else {
            return Default::default();
        };
        self.solutions
            .iter()
            .filter_map(|line| crate::play::replay(&start, line).ok())
            .filter(|end| crate::play::outcome(&start, end) == crate::play::Outcome::Won)
            .map(|end| WinKind::of(&end))
            .collect()
    }

    /// The puzzle made `k` steps harder for each kind of win in `kinds`:
    /// the opponent at `k` more life (`Life`), with `k` fewer poison
    /// counters (`Poison`: one more needed is otherwise inexpressible),
    /// with `k` more cards at the bottom of their library (`Mill`: copies
    /// of the bottom card). `None` when a kind can't be made harder that
    /// way (`Other`, too few poison counters, an empty library). The
    /// stored solutions are kept (they may no longer win).
    pub fn harder(&self, kinds: &std::collections::BTreeSet<WinKind>, k: u32) -> Option<Puzzle> {
        let mut p = self.clone();
        for kind in kinds {
            match kind {
                WinKind::Life => p.state.player_mut(OPP).life += k as i32,
                WinKind::Poison => {
                    let n = p.state.player(OPP).poison().checked_sub(k)?;
                    p.state.player_mut(OPP).set_poison(n);
                }
                WinKind::Mill => p.state = with_library_cards(&p.state, k)?,
                WinKind::Other => return None,
            }
        }
        Some(p)
    }
}

/// `state` with `k` copies of the opponent's bottom library card put under
/// it (new objects, through the saved form: every field as the card's).
fn with_library_cards(state: &GameState, k: u32) -> Option<GameState> {
    let mut v = serde_json::to_value(state).ok()?;
    let next = v["next_object_id"].as_u64()?;
    let bottom = v["players"][OPP.0 as usize]["library"]
        .as_array()?
        .last()?
        .as_u64()?;
    let card = v["objects"][bottom.to_string()].clone();
    for i in 0..u64::from(k) {
        let id = next + i;
        let mut copy = card.clone();
        copy["id"] = id.into();
        v["objects"].as_object_mut()?.insert(id.to_string(), copy);
        v["players"][OPP.0 as usize]["library"]
            .as_array_mut()?
            .push(id.into());
    }
    v["next_object_id"] = (next + u64::from(k)).into();
    serde_json::from_value(v).ok()
}

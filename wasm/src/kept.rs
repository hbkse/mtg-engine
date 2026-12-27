//! The states the engine keeps for the client, which names them by a
//! reference (`"#12"`) in place of sending their JSON.

use crate::{err, parse};
use mtg_engine::GameState;
use std::cell::RefCell;
use std::rc::Rc;

/// How many states are kept: those of a combat tried in each way to block,
/// and the ones shown meanwhile.
const MAX: usize = 32;

#[derive(Default)]
struct Kept {
    /// Those used last at the end.
    states: Vec<(u32, Rc<GameState>)>,
    next: u32,
    applied: Option<String>,
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
}

/// The state that `text` is: its JSON, or a reference to one kept; if it's
/// neither, the answer that says so.
pub fn state(text: &str) -> Result<Rc<GameState>, String> {
    let Some(reference) = text.strip_prefix('#') else {
        return parse(text, "state").map(Rc::new).map_err(err);
    };
    let found = KEPT.with_borrow_mut(|kept| {
        let id: u32 = reference.parse().ok()?;
        let at = kept.states.iter().position(|(i, _)| *i == id)?;
        let used = kept.states.remove(at);
        let state = used.1.clone();
        kept.states.push(used);
        Some(state)
    });
    found.ok_or_else(|| {
        serde_json::json!({ "error": "that state isn't kept any more", "not_kept": true })
            .to_string()
    })
}

/// Keeps `state`, in place of the one unused the longest if there are too
/// many: the reference to it.
pub fn keep(state: Rc<GameState>) -> String {
    KEPT.with_borrow_mut(|kept| {
        if kept.states.len() == MAX {
            kept.states.remove(0);
        }
        kept.next += 1;
        kept.states.push((kept.next, state));
        format!("#{}", kept.next)
    })
}

pub fn set_applied(reference: Option<String>) {
    KEPT.with_borrow_mut(|kept| kept.applied = reference);
}

pub fn applied() -> Option<String> {
    KEPT.with_borrow(|kept| kept.applied.clone())
}

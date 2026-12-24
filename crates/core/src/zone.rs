//! Zones (rule 400).
//!
//! Rules embodied here: 400.1: the seven zones (`Zone`); 400.2: library and hand
//! are hidden, the rest public; 401.1: each player's deck becomes
//! their library; 402.1: the hand; 403.1 / 403.3: the battlefield, shared, where
//! every object is a permanent; 404.1: each player's graveyard, their discard
//! pile; 405.1: the stack; 406.1 / 406.2: exile, where exiled objects go from
//! any zone; 408.1: the command zone, where emblems, dungeons and a
//! companion are.

use crate::ids::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Zone {
    Library(PlayerId),
    Hand(PlayerId),
    Battlefield,
    Graveyard(PlayerId),
    Stack,
    Exile,
    Command,
    /// Not a zone of the rules: a phased-out permanent (rules 702.26b-d),
    /// which is still on the battlefield but is treated as though it
    /// doesn't exist, so the engine keeps it out of the battlefield (and of
    /// every zone) until it phases in, with the same object
    /// (`GameObject::phased_out` says how it phased out).
    PhasedOut,
    /// Not a zone of the rules either (rule 400.11: outside the game isn't
    /// a zone): a card its owner is playing from outside the game (rule
    /// 400.11b), given an object for the time it takes to play it: it
    /// moves on to the stack (601.2a) or the battlefield (305.1) in the
    /// same action, or the action is refused and the card stays in the
    /// owner's `sideboard`. Only while a decision offers it (cast any number
    /// of spells from among cards outside the game, 608.2g; an opponent
    /// choosing its mode, 700.2e) does an object stay here between actions;
    /// one not played then goes back to the sideboard.
    Outside(PlayerId),
}

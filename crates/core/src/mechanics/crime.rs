//! Crime (rule 700.13): "A player commits a crime as that player casts a
//! spell, activates an ability, or puts a triggered ability on the stack
//! and that spell or ability targets at least one opponent; at least one
//! permanent, spell, or ability an opponent controls; and/or at least one
//! card in an opponent's graveyard."
//!
//! Built as one event, `GameEvent::CommittedCrime`, recorded by
//! [`commit`] at the three moments the rule names: as a spell becomes cast
//! (601.2i, `casting::cast_spell`), as an ability is activated (602.2b,
//! `casting::activate_ability`) and as a triggered ability is put on the
//! stack with its targets (603.3d, `triggers::push`). Each spell or ability
//! commits at most one crime, however many of its targets make it one.
//! The targets are judged as they were chosen: a crime isn't undone if
//! they change or become illegal, and nothing happens again as it resolves.
//! Mana abilities have no targets (605.1a) and copies are neither cast,
//! activated nor put on the stack by a player (707.10), so neither commits
//! a crime.
//!
//! Cards read it like any event: "whenever you commit a crime" is
//! [`Trigger::commits_crime`], "if you've committed a crime this turn" is
//! [`Condition::committed_crime_this_turn`].

use crate::ability::{Trigger, Who};
use crate::effect::Condition;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::Target;
use crate::zone::Zone;

impl Trigger {
    /// "Whenever [who] commit(s) a crime" (rule 700.13). The player is
    /// `PlayerRef::Triggering`.
    pub fn commits_crime(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::CommittedCrime).by(who))
    }
}

impl Condition {
    /// "If / as long as you've committed a crime this turn" (rule 700.13).
    pub fn committed_crime_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::new(EventKind::CommittedCrime).by(Who::You))
    }
}

/// Rule 700.13: `player` cast, activated or put on the stack the spell or
/// ability `by` with these targets; if any of them is an opponent, a
/// permanent, spell or ability an opponent controls, or a card in an
/// opponent's graveyard, they commit a crime (once).
pub(crate) fn commit(s: &mut GameState, player: PlayerId, by: ObjectId, targets: &[Target]) {
    if targets.iter().any(|t| is_crime(s, player, *t)) {
        crate::engine::triggers::fire(s, GameEvent::CommittedCrime { player, by });
    }
}

/// Whether targeting `target` is a crime for `player` (rule 700.13).
fn is_crime(s: &GameState, player: PlayerId, target: Target) -> bool {
    match target {
        Target::Player(p) => p != player,
        Target::Object(id) => match s.object(id) {
            Some(o) => match o.zone {
                // A permanent or spell an opponent controls (one they own
                // but you control isn't; one you own but they control is).
                Zone::Battlefield | Zone::Stack => o.controller != player,
                // A card in an opponent's graveyard.
                Zone::Graveyard(owner) => owner != player,
                _ => false,
            },
            // An activated or triggered ability on the stack an opponent
            // controls.
            None => s
                .stack
                .iter()
                .any(|e| e.ability_id == Some(id) && e.controller != player),
        },
        Target::Unchosen => false,
    }
}

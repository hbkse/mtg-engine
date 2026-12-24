//! Rad counters (rules 122.1i, 729): a kind of counter a player has
//! (`CounterKind::rad`), given, removed and proliferated like any other.
//!
//! - Rule 729.1: the inherent triggered ability has no source and is
//!   controlled by the active player: [`inherent_triggers`], one of the
//!   extension points in `mechanics` (`Effect::Radiation`, [`radiate`]).
//! - Rule 729.1a: life lost "from radiation" is life lost to that ability,
//!   the event `ProposedEvent::LifeLostFromRadiation` replaces.

use crate::effect::{Amount, Condition, Effect, PlayerRef};
use crate::event::GameEvent;
use crate::ids::PlayerId;
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::Target;
use crate::turn::Step;

impl Amount {
    /// The number of rad counters the player has (rule 122.1i).
    pub fn rad_counters(player: PlayerRef) -> Amount {
        Amount::PlayerCounters(player, CounterKind::rad())
    }
}

impl Effect {
    /// "[Player] gets N rad counters" (rule 122.1i).
    pub fn rad_counters(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::rad(), count)
    }
}

/// Rule 729.1: the inherent ability, triggering on `event` for the player
/// whose turn it is, who controls it. Once on the stack: the intervening
/// "if" again (603.4), then the rest.
pub(crate) fn inherent_triggers(
    s: &GameState,
    event: &GameEvent,
) -> Option<super::InherentTrigger> {
    let GameEvent::StepBegan {
        step: Step::PrecombatMain,
        player,
    } = event
    else {
        return None;
    };
    if s.player(*player).counter(&CounterKind::rad()) == 0 {
        return None;
    }
    Some(super::InherentTrigger {
        controller: *player,
        name: "Radiation",
        text: "At the beginning of each player's precombat main phase, if that player has one or more rad counters, that player mills a number of cards equal to the number of rad counters they have. For each nonland card milled this way, that player loses 1 life and removes one rad counter from themselves.",
        effect: Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::rad_counters(PlayerRef::Controller),
                n: 1,
            },
            Effect::Radiation,
        ),
        object: None,
        player: None,
    })
}

/// Rule 729.1: `player` mills a card for each rad counter they have; for each
/// nonland card milled this way (wherever it went, 701.17c), they lose 1 life
/// and remove a rad counter from themselves.
pub(crate) fn radiate(s: &mut GameState, player: PlayerId) {
    use crate::engine::resolve::{fire_milled, mill, remove_counters_from};
    let rad = CounterKind::rad();
    let count = s.player(player).counter(&rad);
    let milled = mill(s, player, count)
        .into_iter()
        .map(|card| (player, card))
        .collect();
    let nonland = fire_milled(s, milled)
        .into_iter()
        .filter(|card| s.object(*card).is_some_and(|o| !o.card.is_land()))
        .count();
    for _ in 0..nonland {
        crate::engine::damage::lose_life_from_radiation(s, player);
        remove_counters_from(s, Target::Player(player), &rad, 1, Some(player));
    }
}

//! The monarch (rule 726).
//!
//! - 726.1 / 726.3: a designation at most one player has,
//!   `GameState::monarch`, none until an effect has a player become the
//!   monarch. Cards write `Effect::become_monarch(who)`; [`become_`] moves
//!   it. The monarch doesn't become the monarch again: nothing happens, and
//!   nothing triggers.
//! - 726.2: its two inherent triggered abilities have no source and are
//!   controlled by the player who was the monarch as they triggered:
//!   [`inherent_triggers`], one of the extension points in `mechanics`.
//! - 726.5: what's asked about "the monarch" (`PlayerRef::Monarch`,
//!   `ControllerFilter::Monarch`) is about no one while there is none.
//! - "You can't become the monarch" is `ProposedEvent::BecomesMonarch` in a
//!   `StaticAbility::Cant`.

use super::InherentTrigger;
use crate::ability::{ProposedEvent, Trigger, Who};
use crate::card::CardType;
use crate::effect::{Condition, Effect, PlayerRef, That};
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::state::GameState;
use crate::target::Target;
use crate::turn::Step;

const NAME: &str = "The Monarch";

impl Effect {
    /// "[Player] becomes the monarch" (rule 726.1).
    pub fn become_monarch(who: PlayerRef) -> Effect {
        Effect::BecomeMonarch(who)
    }
}

impl EventFilter {
    /// [Who] became the monarch (rule 726.3), not already being it.
    pub fn became_monarch(who: Who) -> EventFilter {
        EventFilter::new(EventKind::BecameMonarch).by(who)
    }
}

impl Trigger {
    /// "Whenever [who] become(s) the monarch". The player is
    /// `PlayerRef::Triggering`.
    pub fn becomes_monarch(who: Who) -> Trigger {
        Trigger::On(EventFilter::became_monarch(who))
    }
}

impl Condition {
    /// "If / as long as you're the monarch" (rule 726.1).
    pub fn you_are_the_monarch() -> Condition {
        Condition::is_the_monarch(PlayerRef::Controller)
    }
    /// "If [that player] is the monarch"; of several players, that one of
    /// them is ("if an opponent is the monarch" is
    /// `PlayerRef::EachOpponent`).
    pub fn is_the_monarch(who: PlayerRef) -> Condition {
        Condition::IsMonarch(who)
    }
    /// "If there is no monarch" (rule 726.1).
    pub fn no_monarch() -> Condition {
        Condition::Not(Box::new(Condition::is_the_monarch(PlayerRef::EachPlayer)))
    }
    /// "If [you] were the monarch as the turn began".
    pub fn was_the_monarch_as_turn_began(who: PlayerRef) -> Condition {
        Condition::WasMonarchAsTurnBegan(who)
    }
}

/// Rules 726.1 / 726.3: `player` becomes the monarch, and whoever was it no
/// longer is.
pub(crate) fn become_(s: &mut GameState, player: PlayerId) {
    if !s.player(player).in_game() || s.monarch == Some(player) {
        return;
    }
    // Rule 101.2: "you can't become the monarch".
    if s.player_cant(player, |event| match event {
        ProposedEvent::BecomesMonarch { who } => Some(*who),
        _ => None,
    }) {
        return;
    }
    let previous = s.monarch.replace(player);
    // "The monarch controls enchanted creature."
    crate::engine::control::settle(s);
    s.log(msg!("log-becomes-monarch", player = s.player_arg(player)));
    crate::engine::triggers::fire(s, GameEvent::BecameMonarch { player, previous });
}

/// Who was the monarch as this turn began: whoever the first to become it
/// this turn took it from.
pub(crate) fn as_turn_began(s: &GameState) -> Option<PlayerId> {
    s.history
        .this_turn
        .of(crate::event::EventKind::BecameMonarch)
        .find_map(|(_, e)| match e {
            GameEvent::BecameMonarch { previous, .. } => Some(*previous),
            _ => None,
        })
        .unwrap_or(s.monarch)
}

/// Rule 726.2: the monarch's abilities that trigger on `event`.
pub(crate) fn inherent_triggers(s: &GameState, event: &GameEvent) -> Option<InherentTrigger> {
    let monarch = s.monarch?;
    match event {
        GameEvent::StepBegan {
            step: Step::End,
            player,
        } if *player == monarch => Some(InherentTrigger {
            controller: monarch,
            name: NAME,
            text: "At the beginning of the monarch's end step, that player draws a card.",
            effect: Effect::draw(1),
            object: None,
            player: Some(monarch),
        }),
        // Once for each creature.
        GameEvent::DamageDealt {
            source,
            player: Some(dealt),
            combat: true,
            ..
        } if *dealt == monarch => {
            // Rule 608.2h: as it last existed, if it's gone.
            let creature = s
                .characteristics_arc(*source)
                .or_else(|| s.last_known.get(source).map(|o| o.card.clone()))
                .is_some_and(|c| c.has_type(CardType::Creature));
            creature.then(|| InherentTrigger {
                controller: monarch,
                name: NAME,
                text: "Whenever a creature deals combat damage to the monarch, its controller becomes the monarch.",
                effect: Effect::become_monarch(PlayerRef::ControllerOf(That::Triggering)),
                object: Some(Target::Object(*source)),
                player: Some(monarch),
            })
        }
        _ => None,
    }
}

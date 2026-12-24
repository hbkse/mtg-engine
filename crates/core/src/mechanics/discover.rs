//! Discover (keyword action 701.57), built like cascade (702.85):
//! `Effect::Discover` exiles cards from the top of the player's library
//! until a nonland card with mana value N or less (`Effect::ExileFromTopUntil`),
//! offers that card to be cast without paying its mana cost while the
//! effect resolves (608.2g; `EffectChoice::CastIfAble`, optional and free),
//! allowed only if the resulting spell's mana value is N or less
//! (`PlayPermission::spell_max_mana_value`, judged as the spell is proposed,
//! 601.2b-c: an Adventure or a modal double-faced card's back face by its
//! own mana value); if it isn't cast it goes to the player's hand; the rest
//! go to the bottom in a random order. Then `GameEvent::Discovered`
//! (701.57b: they discovered even if some or all of it was impossible),
//! which [`Trigger::discovers`] watches, its amount N ("discover again for
//! the same value"). Rule 701.57c: the discovered card is the final card
//! exiled, if its mana value is N or less; afterwards it's
//! its result (`Objects::named`) in the same resolution (judged as it was in exile),
//! and its number is 1 if there was one.
//!
//! The discovering player may be another player than the effect's
//! controller ("that player discovers X"): they exile from their own
//! library and cast the card themselves.

use crate::ability::{Trigger, Who};
use crate::card::CardType;
use crate::effect::{Amount, Effect, PlayerRef};
use crate::event::{EventFilter, EventKind};
use crate::target::{FilterZone, ObjectFilter};

impl Effect {
    /// "[Player] discovers N" (rule 701.57a), N computed as it begins
    /// (608.2h): "discover 3" is `Effect::discover(PlayerRef::Controller,
    /// Amount::Fixed(3))`.
    pub fn discover(player: PlayerRef, n: Amount) -> Effect {
        Effect::Discover { player, n }
    }
}

impl Trigger {
    /// "Whenever [who] discover(s)" (rule 701.57b): the discovered card (if
    /// any) is `Objects::Triggering`, the player `PlayerRef::Triggering`;
    /// `Amount::EventAmount` is N.
    pub fn discovers(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Discovered).by(who))
    }
}

/// Rule 701.57a: a nonland card with mana value `n` or less, where the
/// exiling stops.
pub(crate) fn discoverable(n: u32) -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any)
        .not_type(CardType::Land)
        .max_mana_value_amount(Amount::Fixed(n as i32))
}

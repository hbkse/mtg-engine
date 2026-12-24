use crate::helpers::*;
use crate::ids::DOUBLECAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Doublecast: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOUBLECAST, "Doublecast", "{R}{R}").spell(
        vec![],
        Effect::Delayed {
            at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
            effect: Box::new(Effect::copy_spell(Objects::Triggering)),
            targets: vec![],
            this_turn: true,
        },
    )
}

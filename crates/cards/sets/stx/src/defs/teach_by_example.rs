use crate::helpers::*;
use crate::ids::TEACH_BY_EXAMPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Teach by Example: ({U/R} can be paid with either {U} or {R}.) When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEACH_BY_EXAMPLE, "Teach by Example", "{U/R}{U/R}").spell(
        vec![],
        Effect::Delayed {
            at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
            effect: Box::new(Effect::copy_spell(Objects::Triggering)),
            targets: vec![],
            this_turn: false,
        },
    )
}

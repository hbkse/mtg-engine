use crate::helpers::*;
use crate::ids::OPPRESSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Oppression: Whenever a player casts a spell, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPPRESSION, "Oppression", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever a player casts a spell, that player discards a card."),
    )
}

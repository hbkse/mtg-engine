use crate::helpers::*;
use crate::ids::DIABOLIC_INTENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Diabolic Intent: As an additional cost to cast this spell, sacrifice a creature.
// Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIABOLIC_INTENT, "Diabolic Intent", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
}

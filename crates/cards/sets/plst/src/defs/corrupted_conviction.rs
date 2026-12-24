use crate::helpers::*;
use crate::ids::CORRUPTED_CONVICTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Corrupted Conviction: As an additional cost to cast this spell, sacrifice a creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORRUPTED_CONVICTION, "Corrupted Conviction", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![], Effect::draw(2))
}

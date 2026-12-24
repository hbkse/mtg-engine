use crate::helpers::*;
use crate::ids::VILLAGE_RITES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Village Rites: As an additional cost to cast this spell, sacrifice a creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VILLAGE_RITES, "Village Rites", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![], Effect::draw(2))
}

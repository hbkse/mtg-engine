use crate::helpers::*;
use crate::ids::BLOOD_DIVINATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blood Divination: As an additional cost to cast this spell, sacrifice a creature.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_DIVINATION, "Blood Divination", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![], Effect::draw(3))
}

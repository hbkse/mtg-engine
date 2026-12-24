use crate::helpers::*;
use crate::ids::VIVISECTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vivisection: As an additional cost to cast this spell, sacrifice a creature.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIVISECTION, "Vivisection", "{3}{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![], Effect::draw(3))
}

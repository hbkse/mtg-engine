use crate::ids::CATHARTIC_REUNION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cathartic Reunion: As an additional cost to cast this spell, discard two cards.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CATHARTIC_REUNION, "Cathartic Reunion", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![], Effect::draw(3))
}

use crate::ids::SKULLTAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skulltap: As an additional cost to cast this spell, sacrifice a creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULLTAP, "Skulltap", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(vec![], Effect::draw(2))
}

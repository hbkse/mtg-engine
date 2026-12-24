use crate::ids::MERCILESS_RESOLVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Merciless Resolve: As an additional cost to cast this spell, sacrifice a creature or land.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MERCILESS_RESOLVE, "Merciless Resolve", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Land])
                .you_control(),
        )))
        .spell(vec![], Effect::draw(2))
}

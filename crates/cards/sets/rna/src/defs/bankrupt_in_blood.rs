use crate::helpers::*;
use crate::ids::BANKRUPT_IN_BLOOD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bankrupt in Blood: As an additional cost to cast this spell, sacrifice two creatures.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BANKRUPT_IN_BLOOD, "Bankrupt in Blood", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_permanents(
            creatures_you_control(),
            2,
            vec![],
        )))
        .spell(vec![], Effect::draw(3))
}

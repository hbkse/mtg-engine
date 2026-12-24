use crate::helpers::*;
use crate::ids::CULLING_THE_WEAK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Culling the Weak: As an additional cost to cast this spell, sacrifice a creature.
// Add {B}{B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CULLING_THE_WEAK, "Culling the Weak", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 4])),
        )
}

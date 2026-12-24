use crate::helpers::*;
use crate::ids::HEART_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Heart of Ramos: {T}: Add {R}.
// Sacrifice this artifact: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEART_OF_RAMOS, "Heart of Ramos", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ))
}

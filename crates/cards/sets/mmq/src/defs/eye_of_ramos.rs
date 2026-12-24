use crate::helpers::*;
use crate::ids::EYE_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Eye of Ramos: {T}: Add {U}.
// Sacrifice this artifact: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EYE_OF_RAMOS, "Eye of Ramos", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue])),
        ))
}

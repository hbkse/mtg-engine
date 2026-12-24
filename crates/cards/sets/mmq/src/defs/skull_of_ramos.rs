use crate::helpers::*;
use crate::ids::SKULL_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Skull of Ramos: {T}: Add {B}.
// Sacrifice this artifact: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKULL_OF_RAMOS, "Skull of Ramos", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::add_mana(ManaType::Black),
        ))
}

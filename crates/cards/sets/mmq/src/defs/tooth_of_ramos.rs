use crate::helpers::*;
use crate::ids::TOOTH_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Tooth of Ramos: {T}: Add {W}.
// Sacrifice this artifact: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOOTH_OF_RAMOS, "Tooth of Ramos", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::add_mana(ManaType::White),
        ))
}

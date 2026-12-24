use crate::ids::OBELISK_OF_ESPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, White};

// Obelisk of Esper: {T}: Add {W}, {U}, or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_ESPER, "Obelisk of Esper", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue, Black]))
}

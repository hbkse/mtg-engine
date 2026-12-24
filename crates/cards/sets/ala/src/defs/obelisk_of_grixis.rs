use crate::ids::OBELISK_OF_GRIXIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, Red};

// Obelisk of Grixis: {T}: Add {U}, {B}, or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_GRIXIS, "Obelisk of Grixis", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black, Red]))
}
